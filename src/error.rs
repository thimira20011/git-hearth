//! Library error types for `git-hearth`.

use std::fmt;
use std::io;
use thiserror::Error;

/// Output image format associated with encoding operations.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum OutputFormat {
    /// Animated `GIF89a` output.
    Gif,
    /// Static PNG output.
    Png,
    /// Animated PNG (`APNG`) output.
    Apng,
}

impl OutputFormat {
    /// Returns the lowercase canonical file extension for this format.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Gif => "gif",
            Self::Png => "png",
            Self::Apng => "apng",
        }
    }
}

impl fmt::Display for OutputFormat {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Typed error enum for all fallible library operations.
#[derive(Debug, Error)]
#[non_exhaustive]
pub enum HearthError {
    /// Invalid username, date string, scale, or CLI/config parameter.
    #[error("invalid argument '{field}': {reason}")]
    InvalidInput {
        /// Name of the invalid parameter.
        field: &'static str,
        /// Human-readable validation reason (lowercase).
        reason: String,
    },

    /// GitHub API returned 404 or user does not exist.
    #[error("github user '{username}' not found")]
    UserNotFound {
        /// Requested GitHub login.
        username: String,
    },

    /// GitHub API rejected credentials (401/403 without rate-limit).
    #[error("github authentication failed: {message}")]
    Unauthorized {
        /// Sanitized error explanation (never includes raw tokens).
        message: String,
    },

    /// GitHub API rate limit exhausted.
    #[error("github rate limit exceeded (resets at unix epoch {reset_epoch:?})")]
    RateLimited {
        /// Optional UTC unix timestamp when the rate limit resets.
        reset_epoch: Option<u64>,
    },

    /// Network, HTTP status, or JSON parsing failure while talking to GitHub.
    #[error("github api request failed (status {status:?}): {message}")]
    GitHubApi {
        /// HTTP status code if a response was received.
        status: Option<u16>,
        /// Error detail.
        message: String,
    },

    /// GIF or PNG encoding failure.
    #[error("failed to encode {format:?}: {message}")]
    Encode {
        /// Format being encoded.
        format: OutputFormat,
        /// Underlying encoder error message.
        message: String,
    },

    /// Underlying filesystem or writer I/O error.
    #[error("i/o error")]
    Io(#[from] io::Error),
}

/// Crate-wide result alias.
pub type Result<T> = std::result::Result<T, HearthError>;

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error as _;

    #[test]
    fn hearth_error_is_send_and_sync() {
        fn assert_send_sync<T: Send + Sync + 'static>() {}
        assert_send_sync::<HearthError>();
        assert_send_sync::<OutputFormat>();
    }

    #[test]
    fn display_messages_are_lowercase_without_trailing_period() {
        let samples = [
            HearthError::InvalidInput {
                field: "scale",
                reason: "must be between 1 and 4".to_owned(),
            },
            HearthError::UserNotFound {
                username: "ghost".to_owned(),
            },
            HearthError::Unauthorized {
                message: "bad credentials".to_owned(),
            },
            HearthError::RateLimited {
                reset_epoch: Some(1_700_000_000),
            },
            HearthError::GitHubApi {
                status: Some(502),
                message: "bad gateway".to_owned(),
            },
            HearthError::Encode {
                format: OutputFormat::Gif,
                message: "buffer write failed".to_owned(),
            },
            HearthError::Io(io::Error::new(io::ErrorKind::NotFound, "missing file")),
        ];

        for err in samples {
            let msg = err.to_string();
            assert_ne!(msg, "");
            assert!(
                msg.chars().next().is_some_and(|c| c.is_ascii_lowercase()),
                "expected lowercase start in error message: {msg}"
            );
            assert!(
                !msg.ends_with('.'),
                "expected no trailing period in error message: {msg}"
            );
        }
    }

    #[test]
    fn io_error_preserves_source_chain() {
        let inner = io::Error::new(io::ErrorKind::PermissionDenied, "access denied");
        let err = HearthError::from(inner);

        assert!(matches!(err, HearthError::Io(_)));
        assert_eq!(err.to_string(), "i/o error");
        let source = err.source().expect("io variant should expose source");
        assert!(source.to_string().contains("access denied"));
    }

    #[test]
    fn output_format_display_and_as_str() {
        assert_eq!(OutputFormat::Gif.as_str(), "gif");
        assert_eq!(OutputFormat::Png.as_str(), "png");
        assert_eq!(OutputFormat::Apng.as_str(), "apng");
        assert_eq!(OutputFormat::Gif.to_string(), "gif");
        assert_eq!(OutputFormat::Png.to_string(), "png");
        assert_eq!(OutputFormat::Apng.to_string(), "apng");
    }
}
