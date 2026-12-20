//! GitHub GraphQL + REST API client, offline response parsers, and mock presets.

use std::collections::{BTreeMap, BTreeSet};
#[cfg(feature = "http")]
use std::fmt;
use std::fmt::Write as _;
#[cfg(feature = "http")]
use std::thread;
#[cfg(feature = "http")]
use std::time::Duration;

use serde::Deserialize;
use serde_json::{Value, json};

use crate::error::{HearthError, Result};
use crate::model::{GitHubStats, MockPreset, SimpleDate};

/// Default GitHub GraphQL v4 API endpoint.
pub const GITHUB_GRAPHQL_ENDPOINT: &str = "https://api.github.com/graphql";
/// Default GitHub REST v3 API base URL.
pub const GITHUB_REST_BASE: &str = "https://api.github.com";

#[cfg(feature = "http")]
const USER_AGENT: &str = concat!("git-hearth/", env!("CARGO_PKG_VERSION"));
#[cfg(feature = "http")]
const GITHUB_API_VERSION: &str = "2022-11-28";
#[cfg(feature = "http")]
const MAX_HTTP_ATTEMPTS: usize = 3;
#[cfg(feature = "http")]
const RETRY_BASE_DELAY_MS: u64 = 400;
#[cfg(feature = "http")]
const MAX_RETRY_AFTER_SECS: u64 = 5;
const REST_EVENTS_WINDOW_DAYS: u32 = 90;

#[cfg(feature = "http")]
enum AttemptOutcome<T> {
    Ok(T),
    Retryable {
        err: HearthError,
        retry_after_ms: Option<u64>,
    },
    Fatal(HearthError),
}

#[cfg(feature = "http")]
const fn is_retryable_status(code: u16) -> bool {
    matches!(code, 500 | 502 | 503 | 504)
}

#[cfg(feature = "http")]
fn parse_retry_after_ms(response: &ureq::Response) -> Option<u64> {
    response
        .header("retry-after")
        .and_then(|value| value.trim().parse::<u64>().ok())
        .map(|secs| secs.min(MAX_RETRY_AFTER_SECS).saturating_mul(1_000))
}

#[cfg(feature = "http")]
fn retry_transient<T, F, S>(max_attempts: usize, mut op: F, mut sleep_fn: S) -> Result<T>
where
    F: FnMut() -> AttemptOutcome<T>,
    S: FnMut(Duration),
{
    let attempts = max_attempts.max(1);
    let mut attempt = 0_usize;
    loop {
        match op() {
            AttemptOutcome::Ok(value) => return Ok(value),
            AttemptOutcome::Fatal(err) => return Err(err),
            AttemptOutcome::Retryable {
                err,
                retry_after_ms,
            } => {
                attempt += 1;
                if attempt >= attempts {
                    return Err(err);
                }
                let shift = u32::try_from(attempt - 1).unwrap_or(0).min(4);
                let backoff_ms = RETRY_BASE_DELAY_MS.saturating_mul(1_u64 << shift);
                let delay_ms = retry_after_ms
                    .unwrap_or(backoff_ms)
                    .min(MAX_RETRY_AFTER_SECS * 1_000);
                sleep_fn(Duration::from_millis(delay_ms));
            }
        }
    }
}

const PRIMARY_USER_QUERY: &str = r"
query($login: String!, $from: DateTime!, $to: DateTime!) {
  user(login: $login) {
    login
    createdAt
    contributionsCollection(from: $from, to: $to) {
      contributionYears
      totalPullRequestContributions
      totalPullRequestReviewContributions
      totalIssueContributions
      contributionCalendar {
        totalContributions
        weeks {
          contributionDays {
            date
            contributionCount
          }
        }
      }
    }
    repositories(
      first: 100
      ownerAffiliations: OWNER
      isFork: false
      orderBy: { field: STARGAZERS, direction: DESC }
    ) {
      nodes {
        stargazerCount
        primaryLanguage {
          name
        }
        languages(first: 5, orderBy: { field: SIZE, direction: DESC }) {
          edges {
            size
            node {
              name
            }
          }
        }
      }
    }
  }
}
";

const ORG_REPOS_USER_QUERY: &str = r"
query($login: String!, $from: DateTime!, $to: DateTime!) {
  user(login: $login) {
    login
    createdAt
    contributionsCollection(from: $from, to: $to) {
      contributionYears
      totalPullRequestContributions
      totalPullRequestReviewContributions
      totalIssueContributions
      contributionCalendar {
        totalContributions
        weeks {
          contributionDays {
            date
            contributionCount
          }
        }
      }
    }
    repositories(
      first: 100
      ownerAffiliations: OWNER
      isFork: false
      orderBy: { field: STARGAZERS, direction: DESC }
    ) {
      nodes {
        stargazerCount
        primaryLanguage {
          name
        }
        languages(first: 5, orderBy: { field: SIZE, direction: DESC }) {
          edges {
            size
            node {
              name
            }
          }
        }
      }
    }
    repositoriesContributedTo(
      first: 50
      contributionTypes: [COMMIT, PULL_REQUEST, REPOSITORY]
      includeUserRepositories: false
      orderBy: { field: STARGAZERS, direction: DESC }
    ) {
      nodes {
        stargazerCount
        primaryLanguage {
          name
        }
        languages(first: 5, orderBy: { field: SIZE, direction: DESC }) {
          edges {
            size
            node {
              name
            }
          }
        }
      }
    }
  }
}
";

/// Options controlling GitHub stats fetching (custom GHES endpoint & contributed org repos).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct FetchOptions<'a> {
    /// Optional custom GitHub GraphQL API endpoint (e.g. GitHub Enterprise Server).
    pub graphql_endpoint: Option<&'a str>,
    /// Blend languages from contributed organization/external repositories (`repositoriesContributedTo`).
    pub include_org_repos: bool,
}

/// Transport abstraction for GitHub GraphQL queries (enables zero-network unit tests).
pub trait GraphqlTransport {
    /// Executes a GraphQL query with JSON variables and returns the raw response body.
    ///
    /// # Errors
    ///
    /// Returns [`HearthError::Unauthorized`], [`HearthError::RateLimited`],
    /// [`HearthError::UserNotFound`], or [`HearthError::GitHubApi`] when the
    /// transport or remote server rejects the request.
    fn execute(&self, query: &str, variables: &Value) -> Result<String>;
}

/// Production [`GraphqlTransport`] backed by `ureq` over pure-Rust TLS.
#[cfg(feature = "http")]
pub struct UreqGraphqlTransport {
    agent: ureq::Agent,
    endpoint: String,
    token: String,
}

#[cfg(feature = "http")]
impl fmt::Debug for UreqGraphqlTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("UreqGraphqlTransport")
            .field("endpoint", &self.endpoint)
            .field("token", &"[redacted]")
            .finish_non_exhaustive()
    }
}

#[cfg(feature = "http")]
impl UreqGraphqlTransport {
    /// Creates a new `ureq` GraphQL transport authenticated with `token`.
    #[must_use]
    pub fn new(token: impl Into<String>) -> Self {
        Self::with_endpoint(token, GITHUB_GRAPHQL_ENDPOINT)
    }

    /// Creates a new `ureq` GraphQL transport targeting a custom GraphQL endpoint.
    #[must_use]
    pub fn with_endpoint(token: impl Into<String>, endpoint: impl Into<String>) -> Self {
        Self {
            agent: build_http_agent(),
            endpoint: endpoint.into(),
            token: token.into(),
        }
    }
}

#[cfg(feature = "http")]
impl GraphqlTransport for UreqGraphqlTransport {
    fn execute(&self, query: &str, variables: &Value) -> Result<String> {
        let payload = json!({
            "query": query,
            "variables": variables,
        });
        let auth_header = format!("bearer {}", self.token);

        retry_transient(
            MAX_HTTP_ATTEMPTS,
            || {
                let response = self
                    .agent
                    .post(&self.endpoint)
                    .set("Authorization", &auth_header)
                    .set("Accept", "application/vnd.github+json")
                    .set("X-GitHub-Api-Version", GITHUB_API_VERSION)
                    .send_json(&payload);

                match response {
                    Ok(resp) => match resp.into_string() {
                        Ok(body) => AttemptOutcome::Ok(body),
                        Err(err) => AttemptOutcome::Retryable {
                            err: HearthError::GitHubApi {
                                status: None,
                                message: sanitize_error_text(
                                    &format!("failed to read graphql response body: {err}"),
                                    Some(&self.token),
                                ),
                            },
                            retry_after_ms: None,
                        },
                    },
                    Err(ureq::Error::Status(code, resp)) => {
                        let retry_after_ms = parse_retry_after_ms(&resp);
                        let err = map_http_status_error(code, resp, Some(&self.token), None);
                        if is_retryable_status(code) {
                            AttemptOutcome::Retryable {
                                err,
                                retry_after_ms,
                            }
                        } else {
                            AttemptOutcome::Fatal(err)
                        }
                    }
                    Err(ureq::Error::Transport(transport)) => AttemptOutcome::Retryable {
                        err: HearthError::GitHubApi {
                            status: None,
                            message: sanitize_error_text(&transport.to_string(), Some(&self.token)),
                        },
                        retry_after_ms: None,
                    },
                }
            },
            thread::sleep,
        )
    }
}

/// Summary metrics extracted from a 365-day contribution calendar.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CalendarMetrics {
    /// Consecutive active days ending on `reference_date` or the preceding grace day.
    pub current_streak: u32,
    /// Longest consecutive active-day streak within the calendar window.
    pub longest_streak: u32,
    /// Longest consecutive zero-contribution gap inside the calendar window.
    pub longest_gap_days: u32,
    /// Calendar days elapsed since the most recent non-zero contribution day.
    pub days_since_last_contribution: u32,
}

/// Fetches GitHub statistics for `username`.
///
/// Uses GitHub GraphQL v4 when `token` is `Some` (single-request primary query plus
/// optional multi-year contribution totals). Falls back to public REST endpoints when
/// `token` is `None`. Aggregates per-repository language scores using
/// `log2(1 + bytes / 1024)` damping so a single oversized vendored repo cannot dominate
/// a developer's primary language.
///
/// # Errors
///
/// Returns:
/// - [`HearthError::InvalidInput`] if `username` is empty or contains invalid characters
/// - [`HearthError::UserNotFound`] if the GitHub user does not exist
/// - [`HearthError::Unauthorized`] if credentials are rejected (HTTP 401/403)
/// - [`HearthError::RateLimited`] if GitHub API rate limits are exhausted (HTTP 403/429)
/// - [`HearthError::GitHubApi`] on network, HTTP, or JSON response parsing failures
#[cfg(feature = "http")]
pub fn fetch_user_stats(
    username: &str,
    token: Option<&str>,
    reference_date: SimpleDate,
) -> Result<GitHubStats> {
    fetch_user_stats_with_endpoint(username, token, None, reference_date)
}

/// Fetches GitHub statistics for `username`, optionally targeting a custom GraphQL `endpoint`
/// (e.g., GitHub Enterprise Server `https://ghe.example.com/api/graphql`).
///
/// Falls back to public REST endpoints when `token` is `None`.
///
/// # Errors
///
/// Returns the same typed [`HearthError`] variants as [`fetch_user_stats`].
#[cfg(feature = "http")]
pub fn fetch_user_stats_with_endpoint(
    username: &str,
    token: Option<&str>,
    graphql_endpoint: Option<&str>,
    reference_date: SimpleDate,
) -> Result<GitHubStats> {
    fetch_user_stats_with_options(
        username,
        token,
        FetchOptions {
            graphql_endpoint,
            include_org_repos: false,
        },
        reference_date,
    )
}

/// Fetches GitHub statistics for `username` using explicit [`FetchOptions`] (supporting custom
/// GraphQL endpoints and optional contributed organization repository language blending).
///
/// Falls back to public REST endpoints when `token` is `None`.
///
/// # Errors
///
/// Returns the same typed [`HearthError`] variants as [`fetch_user_stats`].
#[cfg(feature = "http")]
pub fn fetch_user_stats_with_options(
    username: &str,
    token: Option<&str>,
    options: FetchOptions<'_>,
    reference_date: SimpleDate,
) -> Result<GitHubStats> {
    let valid_username = validate_username(username)?;
    let trimmed_token = token.map(str::trim).filter(|t| !t.is_empty());
    let endpoint = options
        .graphql_endpoint
        .map(str::trim)
        .filter(|url| !url.is_empty())
        .unwrap_or(GITHUB_GRAPHQL_ENDPOINT);

    if let Some(tok) = trimmed_token {
        let transport = UreqGraphqlTransport::with_endpoint(tok, endpoint);
        fetch_user_stats_with_transport_options(
            &transport,
            valid_username,
            reference_date,
            options.include_org_repos,
        )
    } else {
        fetch_user_stats_rest(valid_username, reference_date)
    }
}

/// Fetches GitHub statistics using a caller-supplied [`GraphqlTransport`]
/// (used by tests and custom clients).
///
/// # Errors
///
/// Returns [`HearthError::InvalidInput`] for invalid usernames, or propagates
/// transport and GraphQL parsing errors ([`HearthError::UserNotFound`],
/// [`HearthError::Unauthorized`], [`HearthError::RateLimited`],
/// [`HearthError::GitHubApi`]).
pub fn fetch_user_stats_with_transport(
    transport: &impl GraphqlTransport,
    username: &str,
    reference_date: SimpleDate,
) -> Result<GitHubStats> {
    fetch_user_stats_with_transport_options(transport, username, reference_date, false)
}

/// Fetches GitHub statistics using a caller-supplied [`GraphqlTransport`] with optional
/// contributed organization repository language blending.
///
/// # Errors
///
/// Returns the same errors as [`fetch_user_stats_with_transport`].
pub fn fetch_user_stats_with_transport_options(
    transport: &impl GraphqlTransport,
    username: &str,
    reference_date: SimpleDate,
    include_org_repos: bool,
) -> Result<GitHubStats> {
    let valid_username = validate_username(username)?;
    let window_start = SimpleDate::from_epoch_days(reference_date.to_epoch_days() - 364);
    let variables = json!({
        "login": valid_username,
        "from": format!("{window_start}T00:00:00Z"),
        "to": format!("{reference_date}T23:59:59Z"),
    });

    let query = if include_org_repos {
        ORG_REPOS_USER_QUERY
    } else {
        PRIMARY_USER_QUERY
    };
    let body = transport.execute(query, &variables)?;
    let (mut stats, contribution_years) =
        parse_graphql_response_internal(&body, valid_username, reference_date)?;

    // Optionally sum lifetime multi-year totals in a single aliased GraphQL query.
    // Failure here is non-fatal so primary trailing-year data is always preserved.
    if let Some(lifetime_total) = fetch_multi_year_total(
        transport,
        valid_username,
        &contribution_years,
        reference_date,
    ) {
        stats.total_contributions = lifetime_total.max(stats.contributions_last_year);
    }

    Ok(stats)
}

fn fetch_multi_year_total(
    transport: &impl GraphqlTransport,
    username: &str,
    contribution_years: &[i32],
    reference_date: SimpleDate,
) -> Option<u32> {
    let query = build_multi_year_totals_query(contribution_years, reference_date)?;
    let variables = json!({ "login": username });
    let body = transport.execute(&query, &variables).ok()?;
    parse_multi_year_totals(&body)
}

/// Pure offline parser for GitHub GraphQL JSON payloads (enables deterministic unit tests).
///
/// # Errors
///
/// Returns:
/// - [`HearthError::UserNotFound`] if `data.user` is `null` or GraphQL reports `NOT_FOUND`
/// - [`HearthError::RateLimited`] if the response reports rate-limit exhaustion
/// - [`HearthError::Unauthorized`] if the response reports bad credentials or missing auth
/// - [`HearthError::InvalidInput`] if a timestamp or calendar date in the payload is malformed
/// - [`HearthError::GitHubApi`] if JSON decoding fails or an unknown API error is returned
pub fn parse_graphql_response(
    body: &str,
    requested_username: &str,
    reference_date: SimpleDate,
) -> Result<GitHubStats> {
    let (stats, _) = parse_graphql_response_internal(body, requested_username, reference_date)?;
    Ok(stats)
}

/// Pure helper computing streak and gap metrics from chronologically ordered
/// `(SimpleDate, count)` contribution calendar entries.
///
/// Entries strictly after `reference_date` (such as trailing zero-padded days in
/// GitHub's Sun-Sat week grid) are ignored. Implements the yesterday grace-day rule:
/// if `reference_date` has `0` contributions (or is absent) while the previous day has
/// `> 0`, the active streak remains alive through yesterday.
#[must_use]
pub fn compute_calendar_metrics(
    days: &[(SimpleDate, u32)],
    reference_date: SimpleDate,
) -> CalendarMetrics {
    let mut by_date: BTreeMap<SimpleDate, u32> = BTreeMap::new();
    for &(date, count) in days {
        if date <= reference_date {
            by_date
                .entry(date)
                .and_modify(|existing| *existing = (*existing).max(count))
                .or_insert(count);
        }
    }

    let Some(&first_date) = by_date.keys().next() else {
        return CalendarMetrics::default();
    };

    let first_ep = first_date.to_epoch_days();
    let ref_ep = reference_date.to_epoch_days();

    let active_epochs: Vec<i64> = by_date
        .iter()
        .filter_map(|(&date, &count)| (count > 0).then_some(date.to_epoch_days()))
        .collect();

    let Some(&first_active) = active_epochs.first() else {
        let span = (ref_ep - first_ep + 1).clamp(0, i64::from(u32::MAX)) as u32;
        return CalendarMetrics {
            current_streak: 0,
            longest_streak: 0,
            longest_gap_days: span,
            days_since_last_contribution: span,
        };
    };

    let mut longest_streak = 1_u32;
    let mut run = 1_u32;
    let mut longest_gap = (first_active - first_ep).max(0);

    for pair in active_epochs.windows(2) {
        let prev = pair[0];
        let curr = pair[1];
        if curr == prev + 1 {
            run = run.saturating_add(1);
            longest_streak = longest_streak.max(run);
        } else {
            let gap = (curr - prev - 1).max(0);
            longest_gap = longest_gap.max(gap);
            run = 1;
        }
    }

    let last_active = active_epochs.last().copied().unwrap_or(first_active);
    let trailing_gap = (ref_ep - last_active).max(0);
    longest_gap = longest_gap.max(trailing_gap);

    let current_streak = if last_active == ref_ep || last_active == ref_ep - 1 {
        let mut streak = 1_u32;
        for pair in active_epochs.windows(2).rev() {
            if pair[1] == pair[0] + 1 {
                streak = streak.saturating_add(1);
            } else {
                break;
            }
        }
        streak
    } else {
        0
    };

    CalendarMetrics {
        current_streak,
        longest_streak,
        longest_gap_days: longest_gap.clamp(0, i64::from(u32::MAX)) as u32,
        days_since_last_contribution: trailing_gap.clamp(0, i64::from(u32::MAX)) as u32,
    }
}

/// Builds a rich deterministic [`GitHubStats`] fixture for a given [`MockPreset`]
/// (with optional custom `username_override` to customize the deterministic seed).
#[must_use]
pub fn mock_stats(preset: MockPreset, username_override: Option<&str>) -> GitHubStats {
    let mut stats = match preset {
        MockPreset::RustVeteran => GitHubStats {
            username: "ferris-forge".to_owned(),
            account_age_years: 7,
            account_created: None,
            contributions_last_year: 1_480,
            total_contributions: 5_820,
            current_streak: 21,
            longest_streak: 45,
            longest_gap_days: 16,
            days_since_last_contribution: 0,
            total_stars: 420,
            pr_count: 0,
            review_count: 0,
            issue_count: 0,
            languages: language_map(&[
                ("Rust", 68_000),
                ("C", 14_200),
                ("TOML", 9_500),
                ("Shell", 6_400),
            ]),
        },
        MockPreset::PythonMage => GitHubStats {
            username: "pythia-arcane".to_owned(),
            account_age_years: 5,
            account_created: None,
            contributions_last_year: 860,
            total_contributions: 2_940,
            current_streak: 15,
            longest_streak: 34,
            longest_gap_days: 11,
            days_since_last_contribution: 0,
            total_stars: 185,
            pr_count: 0,
            review_count: 0,
            issue_count: 0,
            languages: language_map(&[
                ("Python", 74_000),
                ("Jupyter Notebook", 22_000),
                ("TypeScript", 8_200),
            ]),
        },
        MockPreset::JsRanger => GitHubStats {
            username: "pixel-ranger".to_owned(),
            account_age_years: 4,
            account_created: None,
            contributions_last_year: 720,
            total_contributions: 2_150,
            current_streak: 9,
            longest_streak: 24,
            longest_gap_days: 14,
            days_since_last_contribution: 1,
            total_stars: 130,
            pr_count: 0,
            review_count: 0,
            issue_count: 0,
            languages: language_map(&[
                ("TypeScript", 58_000),
                ("JavaScript", 31_000),
                ("CSS", 15_400),
                ("HTML", 9_800),
            ]),
        },
        MockPreset::GoArtificer => GitHubStats {
            username: "gopher-cliff".to_owned(),
            account_age_years: 6,
            account_created: None,
            contributions_last_year: 1_180,
            total_contributions: 4_100,
            current_streak: 12,
            longest_streak: 31,
            longest_gap_days: 9,
            days_since_last_contribution: 0,
            total_stars: 260,
            pr_count: 0,
            review_count: 0,
            issue_count: 0,
            languages: language_map(&[("Go", 82_000), ("Shell", 16_500), ("Rust", 11_000)]),
        },
        MockPreset::CppPaladin => GitHubStats {
            username: "iron-frost".to_owned(),
            account_age_years: 9,
            account_created: None,
            contributions_last_year: 1_640,
            total_contributions: 7_900,
            current_streak: 18,
            longest_streak: 40,
            longest_gap_days: 19,
            days_since_last_contribution: 0,
            total_stars: 540,
            pr_count: 0,
            review_count: 0,
            issue_count: 0,
            languages: language_map(&[
                ("C++", 91_000),
                ("C", 34_000),
                ("Assembly", 7_200),
                ("CMake", 5_100),
            ]),
        },
        MockPreset::JavaCleric => GitHubStats {
            username: "guild-cleric".to_owned(),
            account_age_years: 5,
            account_created: None,
            contributions_last_year: 520,
            total_contributions: 2_200,
            current_streak: 6,
            longest_streak: 22,
            longest_gap_days: 10,
            days_since_last_contribution: 0,
            total_stars: 95,
            pr_count: 0,
            review_count: 0,
            issue_count: 0,
            languages: language_map(&[("Kotlin", 48_000), ("Java", 41_000), ("SQL", 12_000)]),
        },
        MockPreset::Newcomer => GitHubStats {
            username: "spark-novice".to_owned(),
            account_age_years: 0,
            account_created: None,
            contributions_last_year: 28,
            total_contributions: 28,
            current_streak: 2,
            longest_streak: 4,
            longest_gap_days: 10,
            days_since_last_contribution: 0,
            total_stars: 3,
            pr_count: 0,
            review_count: 0,
            issue_count: 0,
            languages: language_map(&[("JavaScript", 6_400), ("HTML", 4_100), ("CSS", 3_200)]),
        },
        MockPreset::DormantBard => GitHubStats {
            username: "wandering-lute".to_owned(),
            account_age_years: 4,
            account_created: None,
            contributions_last_year: 145,
            total_contributions: 980,
            current_streak: 0,
            longest_streak: 14,
            longest_gap_days: 42,
            days_since_last_contribution: 28,
            total_stars: 24,
            pr_count: 0,
            review_count: 0,
            issue_count: 0,
            languages: language_map(&[("Ruby", 29_000), ("Markdown", 12_000), ("Lua", 8_500)]),
        },
        MockPreset::EternalLegend => GitHubStats {
            username: "hearth-elder".to_owned(),
            account_age_years: 12,
            account_created: None,
            contributions_last_year: 3_420,
            total_contributions: 24_800,
            current_streak: 42,
            longest_streak: 118,
            longest_gap_days: 15,
            days_since_last_contribution: 0,
            total_stars: 2_850,
            pr_count: 0,
            review_count: 0,
            issue_count: 0,
            languages: language_map(&[
                ("Rust", 142_000),
                ("Python", 56_000),
                ("TypeScript", 41_000),
                ("Go", 28_000),
            ]),
        },
    };

    if let Some(name) = username_override.map(str::trim).filter(|s| !s.is_empty()) {
        name.clone_into(&mut stats.username);
    }

    stats
}

fn language_map(entries: &[(&str, u64)]) -> BTreeMap<String, u64> {
    entries
        .iter()
        .map(|&(name, weight)| (name.to_owned(), weight))
        .collect()
}

#[cfg(feature = "http")]
fn build_http_agent() -> ureq::Agent {
    ureq::AgentBuilder::new()
        .timeout_connect(Duration::from_secs(10))
        .timeout_read(Duration::from_secs(20))
        .timeout_write(Duration::from_secs(10))
        .user_agent(USER_AGENT)
        .build()
}

fn validate_username(username: &str) -> Result<&str> {
    let trimmed = username.trim();
    if trimmed.is_empty() {
        return Err(HearthError::InvalidInput {
            field: "username",
            reason: "username must not be empty".to_owned(),
        });
    }
    if trimmed.len() > 64 {
        return Err(HearthError::InvalidInput {
            field: "username",
            reason: "username must be at most 64 characters".to_owned(),
        });
    }
    let valid_chars = trimmed
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    if !valid_chars || trimmed.starts_with('-') {
        return Err(HearthError::InvalidInput {
            field: "username",
            reason: "username may only contain ASCII letters, digits, hyphens, and underscores"
                .to_owned(),
        });
    }
    Ok(trimmed)
}

fn damp_language_bytes(bytes: u64) -> u64 {
    if bytes == 0 {
        return 0;
    }
    let scaled = ((bytes as f64 / 1024.0 + 1.0).log2() * 1000.0).round() as u64;
    scaled.max(1)
}

fn damp_language_kilobytes(kb: u64) -> u64 {
    if kb == 0 {
        return 1_000;
    }
    let scaled = ((kb as f64 + 1.0).log2() * 1000.0).round() as u64;
    scaled.max(1)
}

fn sanitize_error_text(raw: &str, secret_token: Option<&str>) -> String {
    let cleaned = match secret_token.filter(|t| !t.is_empty()) {
        Some(tok) => raw.replace(tok, "[redacted]"),
        None => raw.to_owned(),
    };
    let trimmed = cleaned.trim().trim_end_matches('.');
    let truncated: String = trimmed.chars().take(240).collect();
    normalize_lowercase_lead(&truncated)
}

fn normalize_lowercase_lead(text: &str) -> String {
    let mut chars = text.chars();
    let Some(first) = chars.next() else {
        return String::new();
    };
    let mut out = String::with_capacity(text.len());
    out.push(first.to_ascii_lowercase());
    out.push_str(chars.as_str());
    out
}

#[cfg(feature = "http")]
fn extract_api_message(raw_body: &str, secret_token: Option<&str>) -> String {
    if let Some(msg) = serde_json::from_str::<Value>(raw_body)
        .ok()
        .and_then(|v| v.get("message").and_then(Value::as_str).map(str::to_owned))
    {
        return sanitize_error_text(&msg, secret_token);
    }
    sanitize_error_text(raw_body, secret_token)
}

#[cfg(feature = "http")]
fn map_http_status_error(
    status: u16,
    response: ureq::Response,
    token: Option<&str>,
    not_found_username: Option<&str>,
) -> HearthError {
    let remaining = response.header("x-ratelimit-remaining").map(str::to_owned);
    let reset_epoch = response
        .header("x-ratelimit-reset")
        .and_then(|v| v.trim().parse::<u64>().ok());
    let has_retry_after = response.header("retry-after").is_some();
    let raw_body = response.into_string().unwrap_or_default();
    let detail = extract_api_message(&raw_body, token);

    match status {
        401 => HearthError::Unauthorized {
            message: if detail.is_empty() {
                "invalid or expired github token".to_owned()
            } else {
                detail
            },
        },
        403 => {
            let is_rate_limited = remaining.as_deref() == Some("0")
                || has_retry_after
                || detail.to_ascii_lowercase().contains("rate limit");
            if is_rate_limited {
                HearthError::RateLimited { reset_epoch }
            } else {
                HearthError::Unauthorized {
                    message: if detail.is_empty() {
                        "github api access forbidden".to_owned()
                    } else {
                        detail
                    },
                }
            }
        }
        404 => {
            if let Some(username) = not_found_username {
                HearthError::UserNotFound {
                    username: username.to_owned(),
                }
            } else {
                HearthError::GitHubApi {
                    status: Some(404),
                    message: if detail.is_empty() {
                        "endpoint not found".to_owned()
                    } else {
                        detail
                    },
                }
            }
        }
        429 => HearthError::RateLimited { reset_epoch },
        code => HearthError::GitHubApi {
            status: Some(code),
            message: if detail.is_empty() {
                format!("unexpected http status {code}")
            } else {
                detail
            },
        },
    }
}

#[derive(Debug, Deserialize)]
struct GraphqlEnvelope {
    #[serde(default)]
    data: Option<GraphqlData>,
    #[serde(default)]
    errors: Vec<GraphqlErrorItem>,
    #[serde(default)]
    message: Option<String>,
}

#[derive(Debug, Deserialize)]
struct GraphqlErrorItem {
    #[serde(default, rename = "type")]
    error_type: Option<String>,
    #[serde(default)]
    message: String,
}

#[derive(Debug, Deserialize)]
struct GraphqlData {
    #[serde(default)]
    user: Option<GraphqlUser>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GraphqlUser {
    #[serde(default)]
    login: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    contributions_collection: Option<GraphqlContributionsCollection>,
    #[serde(default)]
    repositories: Option<GraphqlRepositories>,
    #[serde(default)]
    repositories_contributed_to: Option<GraphqlRepositories>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GraphqlContributionsCollection {
    #[serde(default)]
    contribution_years: Vec<i32>,
    #[serde(default)]
    total_pull_request_contributions: u32,
    #[serde(default)]
    total_pull_request_review_contributions: u32,
    #[serde(default)]
    total_issue_contributions: u32,
    #[serde(default)]
    contribution_calendar: Option<GraphqlContributionCalendar>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GraphqlContributionCalendar {
    #[serde(default)]
    total_contributions: Option<u32>,
    #[serde(default)]
    weeks: Vec<GraphqlContributionWeek>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GraphqlContributionWeek {
    #[serde(default)]
    contribution_days: Vec<GraphqlContributionDay>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GraphqlContributionDay {
    date: String,
    contribution_count: u32,
}

#[derive(Debug, Deserialize)]
struct GraphqlRepositories {
    #[serde(default)]
    nodes: Vec<Option<GraphqlRepositoryNode>>,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct GraphqlRepositoryNode {
    #[serde(default)]
    stargazer_count: u32,
    #[serde(default)]
    primary_language: Option<GraphqlLanguageNode>,
    #[serde(default)]
    languages: Option<GraphqlLanguageConnection>,
}

#[derive(Debug, Deserialize)]
struct GraphqlLanguageConnection {
    #[serde(default)]
    edges: Vec<Option<GraphqlLanguageEdge>>,
}

#[derive(Debug, Deserialize)]
struct GraphqlLanguageEdge {
    #[serde(default)]
    size: u64,
    #[serde(default)]
    node: Option<GraphqlLanguageNode>,
}

#[derive(Debug, Deserialize)]
struct GraphqlLanguageNode {
    #[serde(default)]
    name: String,
}

fn classify_graphql_error(
    error_type: Option<&str>,
    raw_message: &str,
    requested_username: &str,
) -> HearthError {
    let kind = error_type.unwrap_or_default().to_ascii_uppercase();
    let lower = raw_message.to_ascii_lowercase();
    let clean = sanitize_error_text(raw_message, None);

    if kind == "NOT_FOUND" || lower.contains("could not resolve to a user") || lower == "not found"
    {
        return HearthError::UserNotFound {
            username: requested_username.to_owned(),
        };
    }

    if kind == "RATE_LIMITED" || lower.contains("rate limit") {
        return HearthError::RateLimited { reset_epoch: None };
    }

    if kind == "UNAUTHORIZED"
        || kind == "FORBIDDEN"
        || lower.contains("bad credentials")
        || lower.contains("unauthorized")
        || lower.contains("requires authentication")
        || lower.contains("must be authenticated")
    {
        return HearthError::Unauthorized {
            message: if clean.is_empty() {
                "bad credentials".to_owned()
            } else {
                clean
            },
        };
    }

    HearthError::GitHubApi {
        status: None,
        message: if clean.is_empty() {
            "graphql query returned an error".to_owned()
        } else {
            clean
        },
    }
}

fn parse_graphql_response_internal(
    body: &str,
    requested_username: &str,
    reference_date: SimpleDate,
) -> Result<(GitHubStats, Vec<i32>)> {
    let envelope: GraphqlEnvelope =
        serde_json::from_str(body).map_err(|err| HearthError::GitHubApi {
            status: None,
            message: sanitize_error_text(
                &format!("failed to parse github graphql response: {err}"),
                None,
            ),
        })?;

    let user_opt = envelope.data.and_then(|d| d.user);

    // Inspect fatal errors first if no user payload was returned, or if auth/rate-limit failed.
    for err_item in &envelope.errors {
        let classified = classify_graphql_error(
            err_item.error_type.as_deref(),
            &err_item.message,
            requested_username,
        );
        if user_opt.is_none()
            || matches!(
                classified,
                HearthError::RateLimited { .. } | HearthError::Unauthorized { .. }
            )
        {
            return Err(classified);
        }
    }

    let Some(user) = user_opt else {
        if let Some(ref msg) = envelope.message {
            return Err(classify_graphql_error(None, msg, requested_username));
        }
        return Err(HearthError::UserNotFound {
            username: requested_username.trim().to_owned(),
        });
    };

    let username = user
        .login
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map_or_else(|| requested_username.trim().to_owned(), str::to_owned);

    let account_created = match user.created_at.as_deref() {
        Some(ts) => Some(SimpleDate::parse_iso_prefix(ts)?),
        None => None,
    };
    let account_age_years =
        account_created.map_or(0, |created| reference_date.full_years_since(created));

    let mut contribution_years = Vec::new();
    let mut calendar_days: Vec<(SimpleDate, u32)> = Vec::new();
    let mut explicit_total: Option<u32> = None;
    let mut pr_count = 0_u32;
    let mut review_count = 0_u32;
    let mut issue_count = 0_u32;

    if let Some(collection) = user.contributions_collection {
        contribution_years = collection.contribution_years;
        pr_count = collection.total_pull_request_contributions;
        review_count = collection.total_pull_request_review_contributions;
        issue_count = collection.total_issue_contributions;
        if let Some(calendar) = collection.contribution_calendar {
            explicit_total = calendar.total_contributions;
            for week in calendar.weeks {
                for day in week.contribution_days {
                    let date = SimpleDate::parse_iso_prefix(&day.date)?;
                    calendar_days.push((date, day.contribution_count));
                }
            }
        }
    }

    let metrics = compute_calendar_metrics(&calendar_days, reference_date);

    let mut deduped_days: BTreeMap<SimpleDate, u32> = BTreeMap::new();
    for &(date, count) in &calendar_days {
        if date <= reference_date {
            deduped_days
                .entry(date)
                .and_modify(|existing| *existing = (*existing).max(count))
                .or_insert(count);
        }
    }
    let summed_days: u32 = deduped_days
        .values()
        .fold(0_u32, |acc, &c| acc.saturating_add(c));
    let contributions_last_year = explicit_total.unwrap_or(summed_days);

    let mut total_stars = 0_u32;
    let mut languages: BTreeMap<String, u64> = BTreeMap::new();

    if let Some(repos) = user.repositories {
        for repo in repos.nodes.into_iter().flatten() {
            total_stars = total_stars.saturating_add(repo.stargazer_count);
            accumulate_repo_languages(&repo, &mut languages);
        }
    }
    // Blend contributed organization/external repository languages without inflating owned star counts.
    if let Some(org_repos) = user.repositories_contributed_to {
        for repo in org_repos.nodes.into_iter().flatten() {
            accumulate_repo_languages(&repo, &mut languages);
        }
    }

    let stats = GitHubStats {
        username,
        account_age_years,
        account_created,
        contributions_last_year,
        total_contributions: contributions_last_year,
        current_streak: metrics.current_streak,
        longest_streak: metrics.longest_streak,
        longest_gap_days: metrics.longest_gap_days,
        days_since_last_contribution: metrics.days_since_last_contribution,
        total_stars,
        pr_count,
        review_count,
        issue_count,
        languages,
    };

    Ok((stats, contribution_years))
}

fn accumulate_repo_languages(repo: &GraphqlRepositoryNode, languages: &mut BTreeMap<String, u64>) {
    let mut added_edge = false;
    if let Some(lang_conn) = &repo.languages {
        for edge in lang_conn.edges.iter().flatten() {
            if edge.size == 0 {
                continue;
            }
            if let Some(node) = &edge.node {
                let lang_name = node.name.trim();
                if !lang_name.is_empty() {
                    let weight = damp_language_bytes(edge.size);
                    languages
                        .entry(lang_name.to_owned())
                        .and_modify(|v| *v = v.saturating_add(weight))
                        .or_insert(weight);
                    added_edge = true;
                }
            }
        }
    }

    let fallback_lang = (!added_edge)
        .then_some(repo.primary_language.as_ref())
        .flatten()
        .map(|lang| lang.name.trim().to_owned())
        .filter(|name| !name.is_empty());
    if let Some(lang_name) = fallback_lang {
        languages
            .entry(lang_name)
            .and_modify(|v| *v = v.saturating_add(1_000))
            .or_insert(1_000);
    }
}

fn build_multi_year_totals_query(years: &[i32], reference_date: SimpleDate) -> Option<String> {
    let valid_years: BTreeSet<i32> = years
        .iter()
        .copied()
        .filter(|&y| (2008..=reference_date.year).contains(&y))
        .collect();
    if valid_years.len() <= 1 {
        return None;
    }

    let mut query = String::from("query($login: String!) {\n  user(login: $login) {\n");
    for year in valid_years.into_iter().rev().take(25) {
        let to_date = if year == reference_date.year {
            format!("{reference_date}T23:59:59Z")
        } else {
            format!("{year:04}-12-31T23:59:59Z")
        };
        let _ = writeln!(
            query,
            "    y{year}: contributionsCollection(from: \"{year:04}-01-01T00:00:00Z\", to: \"{to_date}\") {{ contributionCalendar {{ totalContributions }} }}"
        );
    }
    query.push_str("  }\n}\n");
    Some(query)
}

fn parse_multi_year_totals(body: &str) -> Option<u32> {
    let value: Value = serde_json::from_str(body).ok()?;
    let user_obj = value.get("data")?.get("user")?.as_object()?;
    let mut found = false;
    let mut sum = 0_u32;

    for (key, entry) in user_obj {
        if !key.starts_with('y') {
            continue;
        }
        if let Some(count) = entry
            .get("contributionCalendar")
            .and_then(|c| c.get("totalContributions"))
            .and_then(Value::as_u64)
        {
            let clamped = u32::try_from(count).unwrap_or(u32::MAX);
            sum = sum.saturating_add(clamped);
            found = true;
        }
    }

    found.then_some(sum)
}

#[derive(Debug, Deserialize)]
struct RestUser {
    #[serde(default)]
    login: Option<String>,
    #[serde(default)]
    created_at: Option<String>,
}

#[derive(Debug, Deserialize)]
struct RestRepo {
    #[serde(default)]
    fork: bool,
    #[serde(default)]
    stargazers_count: u32,
    #[serde(default)]
    language: Option<String>,
    #[serde(default)]
    size: u64,
}

#[derive(Debug, Deserialize)]
struct RestEvent {
    #[serde(default, rename = "type")]
    event_type: String,
    #[serde(default)]
    created_at: Option<String>,
    #[serde(default)]
    payload: Option<RestEventPayload>,
}

#[derive(Debug, Deserialize)]
struct RestEventPayload {
    #[serde(default)]
    size: Option<u32>,
    #[serde(default)]
    commits: Vec<Value>,
}

#[cfg(feature = "http")]
fn rest_get_string(agent: &ureq::Agent, url: &str, username: &str) -> Result<String> {
    retry_transient(
        MAX_HTTP_ATTEMPTS,
        || {
            let response = agent
                .get(url)
                .set("Accept", "application/vnd.github+json")
                .set("X-GitHub-Api-Version", GITHUB_API_VERSION)
                .call();

            match response {
                Ok(resp) => match resp.into_string() {
                    Ok(body) => AttemptOutcome::Ok(body),
                    Err(err) => AttemptOutcome::Retryable {
                        err: HearthError::GitHubApi {
                            status: None,
                            message: sanitize_error_text(
                                &format!("failed to read rest response: {err}"),
                                None,
                            ),
                        },
                        retry_after_ms: None,
                    },
                },
                Err(ureq::Error::Status(code, resp)) => {
                    let retry_after_ms = parse_retry_after_ms(&resp);
                    let err = map_http_status_error(code, resp, None, Some(username));
                    if is_retryable_status(code) {
                        AttemptOutcome::Retryable {
                            err,
                            retry_after_ms,
                        }
                    } else {
                        AttemptOutcome::Fatal(err)
                    }
                }
                Err(ureq::Error::Transport(transport)) => AttemptOutcome::Retryable {
                    err: HearthError::GitHubApi {
                        status: None,
                        message: sanitize_error_text(&transport.to_string(), None),
                    },
                    retry_after_ms: None,
                },
            }
        },
        thread::sleep,
    )
}

#[cfg(feature = "http")]
fn fetch_user_stats_rest(username: &str, reference_date: SimpleDate) -> Result<GitHubStats> {
    let agent = build_http_agent();

    let user_url = format!("{GITHUB_REST_BASE}/users/{username}");
    let user_body = rest_get_string(&agent, &user_url, username)?;

    let repos_url =
        format!("{GITHUB_REST_BASE}/users/{username}/repos?per_page=100&type=owner&sort=updated");
    let repos_body = rest_get_string(&agent, &repos_url, username)?;

    let events_url = format!("{GITHUB_REST_BASE}/users/{username}/events/public?per_page=100");
    let events_body = match rest_get_string(&agent, &events_url, username) {
        Ok(body) => Some(body),
        Err(err @ HearthError::RateLimited { .. }) => return Err(err),
        Err(_) => None,
    };

    parse_rest_fallback(
        &user_body,
        &repos_body,
        events_body.as_deref(),
        username,
        reference_date,
    )
}

/// Pure offline parser for GitHub public REST API responses (`/users/{login}`,
/// `/users/{login}/repos`, and optional `/users/{login}/events/public`).
///
/// # Errors
///
/// Returns [`HearthError::GitHubApi`] if `user_body` or `repos_body` is malformed JSON, or
/// [`HearthError::InvalidInput`] if `created_at` is malformed.
pub fn parse_rest_fallback(
    user_body: &str,
    repos_body: &str,
    events_body: Option<&str>,
    requested_username: &str,
    reference_date: SimpleDate,
) -> Result<GitHubStats> {
    let user: RestUser = serde_json::from_str(user_body).map_err(|err| HearthError::GitHubApi {
        status: None,
        message: sanitize_error_text(&format!("failed to parse github user json: {err}"), None),
    })?;

    let repos: Vec<RestRepo> =
        serde_json::from_str(repos_body).map_err(|err| HearthError::GitHubApi {
            status: None,
            message: sanitize_error_text(
                &format!("failed to parse github repos json: {err}"),
                None,
            ),
        })?;

    let username = user
        .login
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map_or_else(|| requested_username.trim().to_owned(), str::to_owned);

    let account_created = match user.created_at.as_deref() {
        Some(ts) => Some(SimpleDate::parse_iso_prefix(ts)?),
        None => None,
    };
    let account_age_years =
        account_created.map_or(0, |created| reference_date.full_years_since(created));

    let mut total_stars = 0_u32;
    let mut non_fork_repos = 0_u32;
    let mut languages: BTreeMap<String, u64> = BTreeMap::new();

    for repo in repos {
        if repo.fork {
            continue;
        }
        non_fork_repos = non_fork_repos.saturating_add(1);
        total_stars = total_stars.saturating_add(repo.stargazers_count);
        if let Some(lang) = repo
            .language
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
        {
            let weight = damp_language_kilobytes(repo.size);
            languages
                .entry(lang.to_owned())
                .and_modify(|v| *v = v.saturating_add(weight))
                .or_insert(weight);
        }
    }

    let mut daily_counts: BTreeMap<SimpleDate, u32> = BTreeMap::new();
    let mut event_total = 0_u32;
    let mut rest_pr_count = 0_u32;
    let mut rest_review_count = 0_u32;
    let mut rest_issue_count = 0_u32;

    let events: Vec<RestEvent> = events_body
        .and_then(|raw| serde_json::from_str(raw).ok())
        .unwrap_or_default();
    for event in events {
        let mut pr_count = 0_u32;
        let mut review_count = 0_u32;
        let mut issue_count = 0_u32;
        match event.event_type.as_str() {
            "PullRequestEvent" => pr_count = 1,
            "PullRequestReviewEvent" => review_count = 1,
            "IssuesEvent" => issue_count = 1,
            _ => {}
        }
        let count = match event.event_type.as_str() {
            "PushEvent" => event
                .payload
                .as_ref()
                .and_then(|p| p.size.or_else(|| u32::try_from(p.commits.len()).ok()))
                .unwrap_or(1)
                .max(1),
            "PullRequestEvent"
            | "IssuesEvent"
            | "IssueCommentEvent"
            | "PullRequestReviewEvent"
            | "CreateEvent" => 1,
            _ => 0,
        };
        if count == 0 {
            continue;
        }
        let Some(date) = event
            .created_at
            .as_deref()
            .and_then(|ts| SimpleDate::parse_iso_prefix(ts).ok())
            .filter(|&d| d <= reference_date)
        else {
            continue;
        };
        daily_counts
            .entry(date)
            .and_modify(|v| *v = v.saturating_add(count))
            .or_insert(count);
        event_total = event_total.saturating_add(count);
        rest_pr_count = rest_pr_count.saturating_add(pr_count);
        rest_review_count = rest_review_count.saturating_add(review_count);
        rest_issue_count = rest_issue_count.saturating_add(issue_count);
    }

    let days_vec: Vec<(SimpleDate, u32)> = daily_counts.into_iter().collect();
    let metrics = if days_vec.is_empty() && events_body.is_some() {
        CalendarMetrics {
            current_streak: 0,
            longest_streak: 0,
            longest_gap_days: REST_EVENTS_WINDOW_DAYS,
            days_since_last_contribution: REST_EVENTS_WINDOW_DAYS,
        }
    } else {
        compute_calendar_metrics(&days_vec, reference_date)
    };
    let estimated_yearly = event_total.max(non_fork_repos.saturating_mul(12));

    Ok(GitHubStats {
        username,
        account_age_years,
        account_created,
        contributions_last_year: estimated_yearly,
        total_contributions: estimated_yearly,
        current_streak: metrics.current_streak,
        longest_streak: metrics.longest_streak,
        longest_gap_days: metrics.longest_gap_days,
        days_since_last_contribution: metrics.days_since_last_contribution,
        total_stars,
        pr_count: rest_pr_count,
        review_count: rest_review_count,
        issue_count: rest_issue_count,
        languages,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{
        AuroraLevel, Biome, CampTier, CampWorld, FireTier, HeroClass, PetKind, VeteranTier,
        WorldOverrides,
    };

    struct StaticTransport {
        responses: Vec<Result<String>>,
        calls: std::cell::Cell<usize>,
    }

    impl StaticTransport {
        fn single(body: &str) -> Self {
            Self {
                responses: vec![Ok(body.to_owned())],
                calls: std::cell::Cell::new(0),
            }
        }

        fn sequence(responses: Vec<Result<String>>) -> Self {
            Self {
                responses,
                calls: std::cell::Cell::new(0),
            }
        }
    }

    impl GraphqlTransport for StaticTransport {
        fn execute(&self, _query: &str, _variables: &Value) -> Result<String> {
            let idx = self.calls.get();
            self.calls.set(idx + 1);
            match self.responses.get(idx) {
                Some(Ok(body)) => Ok(body.clone()),
                Some(Err(_)) => Err(HearthError::GitHubApi {
                    status: Some(500),
                    message: "simulated transport failure".to_owned(),
                }),
                None => Err(HearthError::GitHubApi {
                    status: None,
                    message: "unexpected extra transport call".to_owned(),
                }),
            }
        }
    }

    fn d(y: i32, m: u8, day: u8) -> SimpleDate {
        SimpleDate::new(y, m, day).expect("valid test date")
    }

    #[test]
    fn calendar_metrics_honors_yesterday_grace_day_and_ignores_future_padding() {
        let ref_date = d(2026, 4, 10);
        let days = [
            (d(2026, 4, 5), 0),
            (d(2026, 4, 6), 2),
            (d(2026, 4, 7), 4),
            (d(2026, 4, 8), 1),
            (d(2026, 4, 9), 3),
            (d(2026, 4, 10), 0), // today has 0 -> grace day preserves 4-day streak!
            (d(2026, 4, 11), 0), // future Sun-Sat week padding -> must be ignored
            (d(2026, 4, 12), 0),
        ];

        let metrics = compute_calendar_metrics(&days, ref_date);
        assert_eq!(metrics.current_streak, 4);
        assert_eq!(metrics.longest_streak, 4);
        assert_eq!(metrics.days_since_last_contribution, 1);
        assert_eq!(metrics.longest_gap_days, 1);
    }

    #[test]
    fn calendar_metrics_breaks_streak_after_two_zero_days_and_measures_gaps() {
        let ref_date = d(2026, 5, 25);
        let days = [
            (d(2026, 5, 1), 3),
            (d(2026, 5, 2), 2),
            (d(2026, 5, 3), 1),
            // 18-day gap (May 4..=May 21)
            (d(2026, 5, 22), 5),
            (d(2026, 5, 23), 4),
            (d(2026, 5, 24), 0),
            (d(2026, 5, 25), 0),
        ];

        let metrics = compute_calendar_metrics(&days, ref_date);
        assert_eq!(metrics.current_streak, 0);
        assert_eq!(metrics.longest_streak, 3);
        assert_eq!(metrics.longest_gap_days, 18);
        assert_eq!(metrics.days_since_last_contribution, 2);
    }

    #[test]
    fn calendar_metrics_handles_empty_and_all_zero_windows() {
        let ref_date = d(2026, 6, 30);
        assert_eq!(
            compute_calendar_metrics(&[], ref_date),
            CalendarMetrics::default()
        );

        let zeros = [(d(2026, 6, 1), 0), (d(2026, 6, 30), 0)];
        let metrics = compute_calendar_metrics(&zeros, ref_date);
        assert_eq!(metrics.current_streak, 0);
        assert_eq!(metrics.longest_streak, 0);
        assert_eq!(metrics.longest_gap_days, 30);
        assert_eq!(metrics.days_since_last_contribution, 30);
    }

    #[test]
    fn parse_graphql_response_damps_languages_and_computes_stats() {
        let payload = r#"{
          "data": {
            "user": {
              "login": "ferris-dev",
              "createdAt": "2019-03-10T12:00:00Z",
              "contributionsCollection": {
                "contributionYears": [2025, 2026],
                "contributionCalendar": {
                  "totalContributions": 640,
                  "weeks": [
                    {
                      "contributionDays": [
                        { "date": "2026-04-01", "contributionCount": 2 },
                        { "date": "2026-04-02", "contributionCount": 3 },
                        { "date": "2026-04-03", "contributionCount": 0 }
                      ]
                    }
                  ]
                }
              },
              "repositories": {
                "nodes": [
                  {
                    "stargazerCount": 120,
                    "languages": {
                      "edges": [
                        { "size": 10240, "node": { "name": "Rust" } }
                      ]
                    }
                  },
                  {
                    "stargazerCount": 40,
                    "languages": {
                      "edges": [
                        { "size": 10240, "node": { "name": "Rust" } }
                      ]
                    }
                  },
                  {
                    "stargazerCount": 10,
                    "languages": {
                      "edges": [
                        { "size": 10240, "node": { "name": "Rust" } }
                      ]
                    }
                  },
                  {
                    "stargazerCount": 5,
                    "languages": {
                      "edges": [
                        { "size": 10240, "node": { "name": "Rust" } }
                      ]
                    }
                  },
                  {
                    "stargazerCount": 1,
                    "languages": {
                      "edges": [
                        { "size": 10485760, "node": { "name": "JavaScript" } }
                      ]
                    }
                  }
                ]
              }
            }
          }
        }"#;

        let stats =
            parse_graphql_response(payload, "ferris-dev", d(2026, 4, 3)).expect("valid graphql");
        assert_eq!(stats.username, "ferris-dev");
        assert_eq!(stats.account_age_years, 7);
        assert_eq!(stats.contributions_last_year, 640);
        assert_eq!(stats.current_streak, 2); // yesterday grace day
        assert_eq!(stats.longest_streak, 2);
        assert_eq!(stats.days_since_last_contribution, 1);
        assert_eq!(stats.total_stars, 176);

        // Four 10 KB Rust repos beat a single bloated 10 MB vendored JS repo due to log2 damping.
        let rust_score = stats.languages.get("Rust").copied().unwrap_or(0);
        let js_score = stats.languages.get("JavaScript").copied().unwrap_or(0);
        assert!(
            rust_score > js_score,
            "expected damped Rust ({rust_score}) > bloated single-repo JS ({js_score})"
        );
    }

    #[test]
    fn parse_graphql_response_maps_typed_errors() {
        let ref_date = d(2026, 4, 10);

        let not_found = r#"{"data":{"user":null},"errors":[{"type":"NOT_FOUND","message":"Could not resolve to a User with the login of 'ghost'."}]}"#;
        assert!(matches!(
            parse_graphql_response(not_found, "ghost", ref_date),
            Err(HearthError::UserNotFound { username }) if username == "ghost"
        ));

        let null_user = r#"{"data":{"user":null}}"#;
        assert!(matches!(
            parse_graphql_response(null_user, "nobody", ref_date),
            Err(HearthError::UserNotFound { username }) if username == "nobody"
        ));

        let rate_limited =
            r#"{"errors":[{"type":"RATE_LIMITED","message":"API rate limit exceeded"}]}"#;
        assert!(matches!(
            parse_graphql_response(rate_limited, "octocat", ref_date),
            Err(HearthError::RateLimited { .. })
        ));

        let rest_style_rate = r#"{"message":"API rate limit exceeded for user ID 1."}"#;
        assert!(matches!(
            parse_graphql_response(rest_style_rate, "octocat", ref_date),
            Err(HearthError::RateLimited { .. })
        ));

        let unauthorized = r#"{"message":"Bad credentials"}"#;
        assert!(matches!(
            parse_graphql_response(unauthorized, "octocat", ref_date),
            Err(HearthError::Unauthorized { .. })
        ));

        let bad_json = "{not valid json";
        assert!(matches!(
            parse_graphql_response(bad_json, "octocat", ref_date),
            Err(HearthError::GitHubApi { .. })
        ));
    }

    #[test]
    fn fetch_user_stats_with_transport_combines_multi_year_totals() {
        let primary = r#"{
          "data": {
            "user": {
              "login": "octocat",
              "createdAt": "2020-01-01T00:00:00Z",
              "contributionsCollection": {
                "contributionYears": [2024, 2025, 2026],
                "contributionCalendar": {
                  "totalContributions": 500,
                  "weeks": []
                }
              },
              "repositories": { "nodes": [] }
            }
          }
        }"#;
        let multi = r#"{
          "data": {
            "user": {
              "y2024": { "contributionCalendar": { "totalContributions": 800 } },
              "y2025": { "contributionCalendar": { "totalContributions": 900 } },
              "y2026": { "contributionCalendar": { "totalContributions": 300 } }
            }
          }
        }"#;

        let transport =
            StaticTransport::sequence(vec![Ok(primary.to_owned()), Ok(multi.to_owned())]);
        let stats = fetch_user_stats_with_transport(&transport, "octocat", d(2026, 4, 10))
            .expect("should succeed");
        assert_eq!(stats.contributions_last_year, 500);
        assert_eq!(stats.total_contributions, 2_000);
        assert_eq!(transport.calls.get(), 2);

        // Secondary multi-year query failure falls back gracefully to trailing-year total.
        let fallback_transport = StaticTransport::sequence(vec![
            Ok(primary.to_owned()),
            Err(HearthError::GitHubApi {
                status: Some(503),
                message: "unavailable".to_owned(),
            }),
        ]);
        let fallback_stats =
            fetch_user_stats_with_transport(&fallback_transport, "octocat", d(2026, 4, 10))
                .expect("primary data still succeeds");
        assert_eq!(fallback_stats.contributions_last_year, 500);
        assert_eq!(fallback_stats.total_contributions, 500);

        // Invalid username is rejected before touching transport.
        let untouched = StaticTransport::single(primary);
        let err = fetch_user_stats_with_transport(&untouched, "../bad", d(2026, 4, 10));
        assert!(matches!(
            err,
            Err(HearthError::InvalidInput {
                field: "username",
                ..
            })
        ));
        assert_eq!(untouched.calls.get(), 0);
    }

    #[test]
    fn rest_fallback_parser_handles_user_repos_and_events() {
        let user_json = r#"{"login": "alice", "created_at": "2021-02-01T00:00:00Z"}"#;
        let repos_json = r#"[
          {"fork": false, "stargazers_count": 50, "language": "Go", "size": 500},
          {"fork": true, "stargazers_count": 9999, "language": "Python", "size": 9000},
          {"fork": false, "stargazers_count": 25, "language": "Rust", "size": 120}
        ]"#;
        let events_json = r#"[
          {"type": "PushEvent", "created_at": "2026-04-09T10:00:00Z", "payload": {"size": 3}},
          {"type": "PullRequestEvent", "created_at": "2026-04-10T08:00:00Z", "payload": {}}
        ]"#;

        let stats = parse_rest_fallback(
            user_json,
            repos_json,
            Some(events_json),
            "alice",
            d(2026, 4, 10),
        )
        .expect("valid rest payload");
        assert_eq!(stats.username, "alice");
        assert_eq!(stats.account_age_years, 5);
        assert_eq!(stats.total_stars, 75); // fork stars excluded
        assert!(!stats.languages.contains_key("Python")); // fork excluded
        assert!(stats.languages.contains_key("Go"));
        assert_eq!(stats.current_streak, 2);
        assert_eq!(stats.days_since_last_contribution, 0);
    }

    #[cfg(feature = "http")]
    #[test]
    fn transport_debug_redacts_token_and_sanitizer_strips_secret() {
        let secret = "ghp_superSecretTokenValue12345";
        let transport = UreqGraphqlTransport::new(secret);
        let debug_out = format!("{transport:?}");
        assert!(!debug_out.contains(secret));
        assert!(debug_out.contains("[redacted]"));

        let cleaned = sanitize_error_text(&format!("Failed using {secret}."), Some(secret));
        assert!(!cleaned.contains(secret));
        assert!(cleaned.starts_with("failed using [redacted]"));
        assert!(!cleaned.ends_with('.'));
    }

    #[test]
    fn mock_stats_covers_all_nine_presets_classes_pets_and_biomes() {
        let date = d(2026, 7, 15);
        let mut seen_classes = Vec::new();
        let mut seen_pets = Vec::new();
        let mut seen_biomes = Vec::new();

        for &preset in MockPreset::all() {
            let stats = mock_stats(preset, None);
            assert_ne!(stats.username, "");
            assert!(stats.total_contributions >= stats.contributions_last_year);
            assert!(!stats.languages.is_empty());

            let world = CampWorld::from_stats(&stats, date, WorldOverrides::default());
            seen_classes.push(world.hero_class);
            seen_pets.push(world.pet);
            seen_biomes.push(world.biome);

            let overridden = mock_stats(preset, Some("  custom-user "));
            assert_eq!(overridden.username, "custom-user");
        }

        // Verify all 7 RPG classes, 7 pets, and 5 biomes are represented across the 9 presets.
        for class in [
            HeroClass::ForgeKnight,
            HeroClass::ArcaneMage,
            HeroClass::ShadowRanger,
            HeroClass::SkyArtificer,
            HeroClass::IronPaladin,
            HeroClass::GuildCleric,
            HeroClass::WanderingBard,
        ] {
            assert!(seen_classes.contains(&class), "missing class {class:?}");
        }
        for pet in [
            PetKind::FerrisCrab,
            PetKind::Owl,
            PetKind::Fox,
            PetKind::Gopher,
            PetKind::Wolf,
            PetKind::Falcon,
            PetKind::CampCat,
        ] {
            assert!(seen_pets.contains(&pet), "missing pet {pet:?}");
        }
        for biome in [
            Biome::ForestClearing,
            Biome::PineSnow,
            Biome::AutumnWoods,
            Biome::ArcaneRuins,
            Biome::CoastalCliff,
        ] {
            assert!(seen_biomes.contains(&biome), "missing biome {biome:?}");
        }

        // Spot-check key story presets.
        let dormant = CampWorld::from_stats(
            &mock_stats(MockPreset::DormantBard, None),
            date,
            WorldOverrides::default(),
        );
        assert!(dormant.banked_hearth);
        assert!(dormant.hero_resting);
        assert!(dormant.has_mossy_log);
        assert!(dormant.has_memory_leaves);

        let legend = CampWorld::from_stats(
            &mock_stats(MockPreset::EternalLegend, None),
            date,
            WorldOverrides::default(),
        );
        assert_eq!(legend.fire_tier, FireTier::Eternal);
        assert_eq!(legend.camp_tier, CampTier::GuildPavilion);
        assert_eq!(legend.veteran_tier, VeteranTier::Elder);
        assert_eq!(legend.aurora, AuroraLevel::Vivid);
        assert!(legend.has_grand_constellation);
    }

    #[cfg(feature = "http")]
    #[test]
    fn retry_transient_retries_5xx_and_stops_immediately_on_fatal() {
        let mut sleeps = Vec::new();
        let mut attempts = 0_usize;
        let recovered = retry_transient(
            3,
            || {
                attempts += 1;
                if attempts < 3 {
                    AttemptOutcome::Retryable {
                        err: HearthError::GitHubApi {
                            status: Some(502),
                            message: "bad gateway".to_owned(),
                        },
                        retry_after_ms: None,
                    }
                } else {
                    AttemptOutcome::Ok("ok")
                }
            },
            |dur| sleeps.push(dur),
        )
        .expect("third attempt should succeed");
        assert_eq!(recovered, "ok");
        assert_eq!(attempts, 3);
        assert_eq!(
            sleeps,
            vec![Duration::from_millis(400), Duration::from_millis(800)]
        );

        let mut fatal_attempts = 0_usize;
        let mut fatal_sleeps = Vec::new();
        let fatal = retry_transient::<&str, _, _>(
            3,
            || {
                fatal_attempts += 1;
                AttemptOutcome::Fatal(HearthError::Unauthorized {
                    message: "bad credentials".to_owned(),
                })
            },
            |dur| fatal_sleeps.push(dur),
        );
        assert!(matches!(fatal, Err(HearthError::Unauthorized { .. })));
        assert_eq!(fatal_attempts, 1);
        assert_eq!(fatal_sleeps, [] as [Duration; 0]);
    }

    #[test]
    fn multi_year_query_clamps_to_reference_date_and_rest_empty_events_mark_dormant() {
        let ref_date = d(2025, 6, 15);
        let query = build_multi_year_totals_query(&[2023, 2024, 2025, 2026], ref_date)
            .expect("multiple valid years");
        assert!(query.contains("y2023:"));
        assert!(query.contains("y2024:"));
        assert!(query.contains("y2025:"));
        assert!(query.contains("2025-06-15T23:59:59Z"));
        assert!(!query.contains("y2026:"));

        let user_json = r#"{"login": "quiet", "created_at": "2020-01-01T00:00:00Z"}"#;
        let repos_json =
            r#"[{"fork": false, "stargazers_count": 3, "language": "Rust", "size": 50}]"#;
        let empty_events = "[]";
        let stats =
            parse_rest_fallback(user_json, repos_json, Some(empty_events), "quiet", ref_date)
                .expect("empty events parse cleanly");
        assert_eq!(stats.current_streak, 0);
        assert_eq!(stats.days_since_last_contribution, REST_EVENTS_WINDOW_DAYS);
        assert_eq!(stats.longest_gap_days, REST_EVENTS_WINDOW_DAYS);
    }

    #[test]
    fn graphql_parses_pr_review_counts_and_contributed_org_repo_languages() {
        let ref_date = d(2026, 6, 15);
        let payload = r#"{
            "data": {
                "user": {
                    "login": "org-dev",
                    "createdAt": "2020-01-01T00:00:00Z",
                    "contributionsCollection": {
                        "contributionYears": [2026],
                        "totalPullRequestContributions": 28,
                        "totalPullRequestReviewContributions": 41,
                        "totalIssueContributions": 12,
                        "contributionCalendar": {
                            "totalContributions": 400,
                            "weeks": [
                                {
                                    "contributionDays": [
                                        { "date": "2026-06-15", "contributionCount": 5 }
                                    ]
                                }
                            ]
                        }
                    },
                    "repositories": {
                        "nodes": [
                            {
                                "stargazerCount": 15,
                                "primaryLanguage": { "name": "Shell" },
                                "languages": {
                                    "edges": [
                                        { "size": 2048, "node": { "name": "Shell" } }
                                    ]
                                }
                            }
                        ]
                    },
                    "repositoriesContributedTo": {
                        "nodes": [
                            {
                                "stargazerCount": 50000,
                                "primaryLanguage": { "name": "Rust" },
                                "languages": {
                                    "edges": [
                                        { "size": 524288, "node": { "name": "Rust" } }
                                    ]
                                }
                            }
                        ]
                    }
                }
            }
        }"#;

        let stats = parse_graphql_response(payload, "org-dev", ref_date).expect("parses cleanly");
        assert_eq!(stats.pr_count, 28);
        assert_eq!(stats.review_count, 41);
        assert_eq!(stats.issue_count, 12);
        // Contributed org repo languages blend in without inflating personal star count.
        assert_eq!(stats.total_stars, 15);
        assert!(stats.languages.get("Rust").copied().unwrap_or(0) > stats.languages["Shell"]);

        let world = CampWorld::from_stats(&stats, ref_date, WorldOverrides::default());
        assert_eq!(world.hero_class, HeroClass::ForgeKnight);
        assert!(world.has_quest_board);
        assert!(world.has_scroll_lectern);
    }
}
