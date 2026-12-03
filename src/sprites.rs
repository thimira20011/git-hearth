//! Compile-time 16-bit pixel sprites (heroes, pets, shelters, props, and `3x5` bitmap font).

use crate::canvas::{Canvas, LayerTag};
use crate::model::{CampTier, HeroClass, PetKind};
use crate::palette::{ClassPalette, PetPalette, Rgba8, ScenePalette};

/// Blits a compact ASCII sprite grid onto `canvas` at top-left `(origin_x, origin_y)`.
fn blit_grid<F>(
    canvas: &mut Canvas,
    origin_x: i32,
    origin_y: i32,
    rows: &[&str],
    tag: LayerTag,
    mut resolve: F,
) where
    F: FnMut(u8) -> Option<Rgba8>,
{
    for (row_idx, row) in rows.iter().enumerate() {
        let py = origin_y + row_idx as i32;
        for (col_idx, byte) in row.bytes().enumerate() {
            if byte == b'.' || byte == b' ' {
                continue;
            }
            if let Some(color) = resolve(byte) {
                canvas.set(origin_x + col_idx as i32, py, color, tag);
            }
        }
    }
}

/// Resolves a semantic hero sprite glyph to its concrete [`Rgba8`] color.
#[inline]
fn resolve_hero_glyph(
    glyph: u8,
    palette: &ClassPalette,
    scarf_accent: Rgba8,
    blinking: bool,
) -> Option<Rgba8> {
    match glyph {
        b'o' => Some(palette.outline),
        b's' => Some(palette.skin),
        b'k' => Some(palette.skin_shadow),
        b'd' => Some(palette.primary_dark),
        b'm' => Some(palette.primary_mid),
        b'l' => Some(palette.primary_light),
        b't' => Some(palette.trim),
        b'g' => Some(palette.metal),
        b'x' => Some(palette.detail),
        b'c' => Some(scarf_accent),
        b'e' => Some(if blinking {
            palette.skin_shadow
        } else {
            palette.outline
        }),
        b'b' => Some(palette.outline.lerp(palette.primary_dark, 96)),
        _ => None,
    }
}

/// Resolves a semantic pet sprite glyph to its concrete [`Rgba8`] color.
#[inline]
fn resolve_pet_glyph(glyph: u8, palette: &PetPalette, blinking: bool) -> Option<Rgba8> {
    match glyph {
        b'o' => Some(palette.outline),
        b'd' => Some(palette.body_dark),
        b'm' => Some(palette.body_mid),
        b'l' => Some(palette.body_light),
        b'a' => Some(palette.accent),
        b'e' => Some(if blinking {
            palette.body_dark
        } else {
            palette.eye
        }),
        _ => None,
    }
}

// ============================================================================
// 16x20 HERO SPRITES (Facing RIGHT toward the campfire)
// Upper body rows 0..13 breathe gently (+1px on exhale); lower legs 13..20 stay grounded.
// ============================================================================

/// Rust — Forge Knight: horned copper-iron helm, heavy pauldrons, glowing forge hammer.
const HERO_FORGE_KNIGHT: [&str; 20] = [
    "....oo...oo.....",
    "...otgoootgo....",
    "....ogggllgo....",
    "....ogmxxggo....",
    "....oggggggo....",
    ".....oooooo.....",
    "...ooodmmlloo...",
    "..odmmdmmllgooo.",
    "..odmmdccclgoxxo",
    ".odmmmdmmllgoxxo",
    ".oddmmdmttlgooo.",
    ".oddmmdmmllgog..",
    "..oodddmmlloog..",
    "....oddmttloog..",
    "....odmd.dloog..",
    "....odmo.dloog..",
    "....obbo.bboog..",
    "....obbo.bboog..",
    "...oobbo.obboo..",
    "....ooo...ooo...",
];

/// Python — Arcane Mage: pointed star-banded wizard hat, cobalt robe, glowing crystal staff.
const HERO_ARCANE_MAGE: [&str; 20] = [
    "................",
    "......ooo.......",
    ".....odmlo......",
    "....odmmllo.....",
    "...oootttloo....",
    "..ooooooooooo...",
    "....okksseo.oxo.",
    "....okksssooxxxo",
    ".....occcco.oxo.",
    "...oodmmlloo.og.",
    "..odmmdmmllo.og.",
    "..odmmdmttlo.og.",
    ".odmmmdmmllo.og.",
    ".oddmmdmmllo.og.",
    "..oodddmmllo.og.",
    "...odmmmttlo.og.",
    "...odmmmmllo.og.",
    "...odmmmmllo.og.",
    "...oobboobbo.og.",
    "...oo.....oo.oo.",
];

/// JS/TS — Shadow Ranger: forest hood, fluttering accent scarf, quiver, recurve bow.
const HERO_SHADOW_RANGER: [&str; 20] = [
    "................",
    ".....ooooo......",
    "....odmmllo.....",
    "...odmmmmllo....",
    "...odkksseo.oo..",
    "...odkkssso..oo.",
    "..ooccccccoo..og",
    ".occoodmmlloo..g",
    "..oooddmmllgo..g",
    "..odmmdmttlgo..g",
    ".odmmmdmmllgo..g",
    ".oddmmdccclgo..g",
    "..oodddmmllo..og",
    "....odmttlo..oo.",
    "....odmd.dlo.oo.",
    "....odmo.dlo....",
    "....obbo.bbo....",
    "....obbo.bbo....",
    "...oobbo.obbo...",
    "....ooo...oo....",
];

/// Go — Sky Artificer: brass aviator goggles, collared sky-coat, brass wrench.
const HERO_SKY_ARTIFICER: [&str; 20] = [
    "................",
    ".....ooooo......",
    "....odmmllo.....",
    "...ootxoxtoo....",
    "...oodkksseo....",
    "....okkssso..oo.",
    ".....occcco.otto",
    "...oodmmlloo.oto",
    "..odmmdmmlloo.to",
    "..odmmdmttllo.to",
    ".odmmmdmmlloo.to",
    ".oddmmdmmllo..to",
    "..oodddmttlo..to",
    "....odmmllo...oo",
    "....odmd.dlo....",
    "....odmo.dlo....",
    "....obbo.bbo....",
    "....obbo.bbo....",
    "...oobbo.obbo...",
    "....ooo...oo....",
];

/// C/C++ — Iron Paladin: plumed steel greathelm, crimson tabard, kite shield.
const HERO_IRON_PALADIN: [&str; 20] = [
    "................",
    ".....ootto......",
    "....ottttoo.....",
    "....ogggllgo....",
    "....ogoooggo....",
    "....oggggggo....",
    ".....oooooo.....",
    "...oogmmllgoo...",
    "..odmgdttlgogoo.",
    "..odmgdttlgogllo",
    ".odmmgdccclgogto",
    ".odmmgdttlgogllo",
    ".oddmmdttlgogllo",
    "..oodddmmlloglo.",
    "....ogmd.glgoo..",
    "....ogmo.glo....",
    "....obbo.bbo....",
    "....obbo.bbo....",
    "...oobbo.obbo...",
    "....ooo...oo....",
];

/// Java/Kotlin — Guild Cleric: hooded circlet mantle, embroidered stole, sunlit lantern-mace.
const HERO_GUILD_CLERIC: [&str; 20] = [
    "................",
    "................",
    ".....ooooo......",
    "....odttllo.....",
    "...odmmmmllo....",
    "...odkksseo.....",
    "...odkkssso.ooo.",
    ".....occccootxxo",
    "...oodmmllootxxo",
    "..odmmdmttloooo.",
    "..odmmdmctlo.og.",
    ".odmmmdmctlo.og.",
    ".oddmmdmttlo.og.",
    "..oodddmmllo.og.",
    "...odmmmttlo.og.",
    "...odmmmmllo.og.",
    "...odmmmmllo.og.",
    "...odmmttllo.og.",
    "...oobboobbo.og.",
    "...ooo...ooo.oo.",
];

/// Default/Other — Wandering Bard: feathered cap, traveler cloak, wooden lute.
const HERO_WANDERING_BARD: [&str; 20] = [
    "................",
    "......ooo..oo...",
    ".....odmlootto..",
    "...oodmmmlloo...",
    "...oodkksseo....",
    "....okkssso.....",
    ".....occcco.....",
    "...oodmmlloo....",
    "..odmmdmmlloo...",
    "..odmmdmmxxtoo..",
    ".odmmmdmxxtxlo..",
    ".oddmmdmxxxloo..",
    "..oodddmmxxoo...",
    "....odmttllo....",
    "....odmd.dlo....",
    "....odmo.dlo....",
    "....obbo.bbo....",
    "....obbo.bbo....",
    "...oobbo.obbo...",
    "....ooo...oo....",
];

/// Returns the static `16x20` sprite grid for a [`HeroClass`].
const fn hero_grid(hero_class: HeroClass) -> &'static [&'static str; 20] {
    match hero_class {
        HeroClass::ForgeKnight => &HERO_FORGE_KNIGHT,
        HeroClass::ArcaneMage => &HERO_ARCANE_MAGE,
        HeroClass::ShadowRanger => &HERO_SHADOW_RANGER,
        HeroClass::SkyArtificer => &HERO_SKY_ARTIFICER,
        HeroClass::IronPaladin => &HERO_IRON_PALADIN,
        HeroClass::GuildCleric => &HERO_GUILD_CLERIC,
        HeroClass::WanderingBard => &HERO_WANDERING_BARD,
    }
}

/// Draws the animated `16x20` hero sprite at top-left `(x, y)` facing right toward the fire.
///
/// Breathing cycles smoothly with period `12` frames (3 breaths per `36`-frame loop),
/// cape hem flutters gently, eyes blink naturally on frames `29..=30`, and when `resting`
/// is `true` the hero settles calmly onto a camp rock beside the hearth.
#[expect(
    clippy::too_many_arguments,
    reason = "matches public API contract in design_spec.md"
)]
pub fn draw_hero(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    hero_class: HeroClass,
    palette: &ClassPalette,
    scarf_accent: Rgba8,
    frame: usize,
    resting: bool,
) {
    let f = frame % 36;
    let breath_dy = i32::from((f % 12) >= 6);
    let cape_shift = if (f % 12) < 6 { 0 } else { -1 };
    let blinking = (f == 29 || f == 30)
        && !matches!(hero_class, HeroClass::ForgeKnight | HeroClass::IronPaladin);

    let grid = hero_grid(hero_class);

    if resting {
        // Seated peaceful silhouette: draw a small camp sitting stone beneath the hero
        // and settle the upper torso lower with tucked legs facing the warm coals.
        let seat_y = y + 14;
        let rock_dark = palette.outline;
        let rock_mid = palette.outline.lerp(palette.metal, 90);
        canvas.fill_rect(x + 2, seat_y + 2, 10, 4, rock_mid, LayerTag::Prop);
        canvas.fill_rect(x + 3, seat_y + 1, 8, 1, rock_dark, LayerTag::Prop);
        canvas.fill_rect(x + 2, seat_y + 5, 10, 1, rock_dark, LayerTag::Prop);

        let rest_y = y + 2 + breath_dy;
        for (row_idx, row) in grid.iter().take(13).enumerate() {
            let py = rest_y + row_idx as i32;
            for (col_idx, byte) in row.bytes().enumerate() {
                if byte == b'.' || byte == b' ' {
                    continue;
                }
                if let Some(color) = resolve_hero_glyph(byte, palette, scarf_accent, blinking) {
                    canvas.set(x + col_idx as i32, py, color, LayerTag::Hero);
                }
            }
        }
        // Folded seated knees + boots resting forward toward fire
        let knee_y = y + 15;
        canvas.fill_rect(x + 5, knee_y, 7, 2, palette.primary_dark, LayerTag::Hero);
        canvas.fill_rect(x + 6, knee_y, 5, 1, palette.primary_mid, LayerTag::Hero);
        canvas.fill_rect(
            x + 9,
            knee_y + 2,
            4,
            2,
            palette.outline.lerp(palette.primary_dark, 96),
            LayerTag::Hero,
        );
        canvas.set(x + 12, knee_y + 3, palette.outline, LayerTag::Hero);
        return;
    }

    // Standing idle: lower legs stay grounded while upper torso & head breathe (+0/+1px).
    for (row_idx, row) in grid.iter().enumerate() {
        let is_upper = row_idx < 13;
        let py = y + row_idx as i32 + if is_upper { breath_dy } else { 0 };
        for (col_idx, byte) in row.bytes().enumerate() {
            if byte == b'.' || byte == b' ' {
                continue;
            }
            // Subtle cape/scarf tail flutter on the trailing left edge (cols 0..=3, rows 6..=12)
            let flutter_dx = if (6..=12).contains(&row_idx) && col_idx <= 3 {
                cape_shift
            } else {
                0
            };
            if let Some(color) = resolve_hero_glyph(byte, palette, scarf_accent, blinking) {
                canvas.set(x + col_idx as i32 + flutter_dx, py, color, LayerTag::Hero);
            }
        }
    }

    // Subtle animated magic/forge sparkle on hero's signature item (period 9)
    let pulse = (f % 9) < 4;
    if pulse {
        match hero_class {
            HeroClass::ArcaneMage => {
                canvas.set(
                    x + 13,
                    y + 7 + breath_dy,
                    Rgba8::rgb(235, 252, 255),
                    LayerTag::Hero,
                );
            }
            HeroClass::GuildCleric => {
                canvas.set(
                    x + 13,
                    y + 7 + breath_dy,
                    Rgba8::rgb(255, 250, 200),
                    LayerTag::Hero,
                );
            }
            HeroClass::ForgeKnight => {
                canvas.set(
                    x + 13,
                    y + 8 + breath_dy,
                    Rgba8::rgb(255, 232, 130),
                    LayerTag::Hero,
                );
            }
            HeroClass::ShadowRanger
            | HeroClass::SkyArtificer
            | HeroClass::IronPaladin
            | HeroClass::WanderingBard => {}
        }
    }
}

// ============================================================================
// 12x10 PET SPRITES (Facing LEFT toward the campfire, 2-frame idle animations)
// ============================================================================

/// Rust — Ferris Crab (Frame A: claws open; Frame B: claws snipped up).
const PET_FERRIS_A: [&str; 10] = [
    "............",
    ".oo......oo.",
    "olao.oo.oalo",
    ".oolmllmloo.",
    ".olmmmmlmmo.",
    "olmeemmeemlo",
    "olmmmmmmmmmo",
    ".ooddddddoo.",
    ".oo.o..o.oo.",
    "............",
];
const PET_FERRIS_B: [&str; 10] = [
    ".oo......oo.",
    "oalo....olao",
    ".oo.oooo.oo.",
    ".oolmllmloo.",
    ".olmmmmlmmo.",
    "olmeemmeemlo",
    "olmmmmmmmmmo",
    ".ooddddddoo.",
    "oo..o..o..oo",
    "............",
];

/// Python — Perched Owl (Frame A: upright; Frame B: wing ruffle & blink).
const PET_OWL_A: [&str; 10] = [
    "....o..o....",
    "...olmmlo...",
    "..olmeemlo..",
    "..olmaamlo..",
    "..olmaaamo..",
    "..olmaadmo..",
    "...olmdmo...",
    "...ooddoo...",
    "....o..o....",
    "...oooooo...",
];
const PET_OWL_B: [&str; 10] = [
    "............",
    "....o..o....",
    "...olmmlo...",
    "..olmeemlo..",
    "..olmaamlo..",
    ".oolmaaamoo.",
    "..olmaadmo..",
    "...ooddoo...",
    "....o..o....",
    "...oooooo...",
];

/// JS/TS — Curled Red Fox (Frame A: tail relaxed; Frame B: fluffy tail swish up).
const PET_FOX_A: [&str; 10] = [
    "..oo..oo....",
    "..oloolo....",
    ".olllllmo...",
    ".olellmmo.oo",
    ".ooaammmoaao",
    "...ommmmaalo",
    "..olmmmmmlo.",
    "..oammmmdoo.",
    "..ooddddoo..",
    "............",
];
const PET_FOX_B: [&str; 10] = [
    "..oo..oo..oo",
    "..oloolo.oao",
    ".olllllmoalo",
    ".olellmmoalo",
    ".ooaammmooo.",
    "...ommmmmlo.",
    "..olmmmmmlo.",
    "..oammmmdoo.",
    "..ooddddoo..",
    "............",
];

/// Go — Cheerful Gopher (Frame A: resting; Frame B: happy 1px bob).
const PET_GOPHER_A: [&str; 10] = [
    "............",
    "..oo....oo..",
    "..oolllloo..",
    ".olaeolaelo.",
    ".olmmmmmmo..",
    ".olmmaammo..",
    ".olmmmmmmmo.",
    "..olmmmmmo..",
    "..ooddddoo..",
    "...oo..oo...",
];
const PET_GOPHER_B: [&str; 10] = [
    "..oo....oo..",
    "..oolllloo..",
    ".olaeolaelo.",
    ".olmmmmmmo..",
    ".olmmaammo..",
    ".olmmmmmmmo.",
    "..olmmmmmo..",
    "..ooddddoo..",
    "...oo..oo...",
    "............",
];

/// C/C++ — Loyal Timber Wolf (Frame A: alert ears; Frame B: ear twitch & calm breath).
const PET_WOLF_A: [&str; 10] = [
    "..oo.oo.....",
    "..ololo.....",
    ".ollllmo....",
    "oolellmmo...",
    ".ooaammmoo..",
    "...oammmmlo.",
    "...oammmmmo.",
    "...olmdmdlo.",
    "...oo.o.ooo.",
    "............",
];
const PET_WOLF_B: [&str; 10] = [
    "..oo..oo....",
    "..olo.lo....",
    ".ollllmo....",
    "oolellmmo...",
    ".ooaammmoo..",
    "...oammmmlo.",
    "...oammmmmo.",
    "...olmdmdlo.",
    "...oo.o.ooo.",
    "............",
];

/// Java/Kotlin — Perched Peregrine Falcon (Frame A: sleek; Frame B: wing flutter).
const PET_FALCON_A: [&str; 10] = [
    "....oooo....",
    "...olmmlo...",
    "..eelmddo...",
    "...oamddoo..",
    "...oamdddo..",
    "...oamdddo..",
    "....oodddoo.",
    ".....o..o...",
    "....oooooo..",
    "............",
];
const PET_FALCON_B: [&str; 10] = [
    "....oooo....",
    "...olmmlo...",
    "..eelmddo...",
    "...oamddooo.",
    "...oamddddo.",
    "...oamdddoo.",
    "....oodddo..",
    ".....o..o...",
    "....oooooo..",
    "............",
];

/// Default/Other — Cozy Camp Cat (Frame A: curled tail; Frame B: swishing tail & blink).
const PET_CAT_A: [&str; 10] = [
    "............",
    "..oo..oo....",
    "..oloolo....",
    ".olmeemlo...",
    ".olmaamlo.oo",
    "..olmmmmoolo",
    ".oolmmmmmlo.",
    ".olammmmdoo.",
    "..oooooooo..",
    "............",
];
const PET_CAT_B: [&str; 10] = [
    "..........oo",
    "..oo..oo..lo",
    "..oloolo.olo",
    ".olmeemlooo.",
    ".olmaamlo...",
    "..olmmmmmo..",
    ".oolmmmmmlo.",
    ".olammmmdoo.",
    "..oooooooo..",
    "............",
];

/// Draws the animated `12x10` companion pet at top-left `(x, y)` facing left toward the fire.
///
/// Cycles seamlessly on period `18` (2 idle cycles per `36`-frame loop) with a phase offset
/// from the hero so hero and pet feel independently alive.
pub fn draw_pet(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    pet: PetKind,
    palette: &PetPalette,
    frame: usize,
) {
    let phase = (frame + 5) % 18;
    let alt_pose = phase >= 9;
    let blinking = (phase == 14 || phase == 15) && matches!(pet, PetKind::Owl | PetKind::CampCat);

    let rows: &[&str; 10] = match (pet, alt_pose) {
        (PetKind::FerrisCrab, false) => &PET_FERRIS_A,
        (PetKind::FerrisCrab, true) => &PET_FERRIS_B,
        (PetKind::Owl, false) => &PET_OWL_A,
        (PetKind::Owl, true) => &PET_OWL_B,
        (PetKind::Fox, false) => &PET_FOX_A,
        (PetKind::Fox, true) => &PET_FOX_B,
        (PetKind::Gopher, false) => &PET_GOPHER_A,
        (PetKind::Gopher, true) => &PET_GOPHER_B,
        (PetKind::Wolf, false) => &PET_WOLF_A,
        (PetKind::Wolf, true) => &PET_WOLF_B,
        (PetKind::Falcon, false) => &PET_FALCON_A,
        (PetKind::Falcon, true) => &PET_FALCON_B,
        (PetKind::CampCat, false) => &PET_CAT_A,
        (PetKind::CampCat, true) => &PET_CAT_B,
    };

    blit_grid(canvas, x, y, rows, LayerTag::Pet, |glyph| {
        resolve_pet_glyph(glyph, palette, blinking)
    });
}

// ============================================================================
// CAMP SHELTERS, GUILD BANNER & RPG PROPS
// ============================================================================

/// Draws the camp shelter (`Bedroll`, `PupTent`, `AdventurerTent`, or `GuildPavilion`)
/// anchored with bottom baseline at `base_y` and horizontal center at `cx`.
pub fn draw_shelter(
    canvas: &mut Canvas,
    cx: i32,
    base_y: i32,
    tier: CampTier,
    palette: &ScenePalette,
    accent: Rgba8,
    gold_crest: bool,
) {
    let outline = palette.fire.char_wood;
    let interior_dark = palette.ground_shadow.lerp(palette.fire.char_wood, 150);
    let interior_warm = interior_dark.lerp(palette.fire.orange, 75);

    match tier {
        CampTier::Bedroll => {
            // Cozy rolled woolen bedroll + small travel pack (18x8)
            let left = cx - 9;
            let top = base_y - 6;
            // Groundsheet
            canvas.fill_rect(left, base_y - 2, 18, 2, palette.canvas_dark, LayerTag::Tent);
            // Blanket body
            canvas.fill_rect(left + 1, top + 1, 15, 4, accent, LayerTag::Tent);
            canvas.fill_rect(
                left + 1,
                top + 1,
                15,
                1,
                accent.lerp(palette.canvas_light, 80),
                LayerTag::Tent,
            );
            canvas.fill_rect(
                left + 1,
                top + 4,
                15,
                1,
                accent.lerp(outline, 90),
                LayerTag::Tent,
            );
            // Rolled pillow end on left
            canvas.fill_rect(left + 1, top, 4, 5, palette.canvas_mid, LayerTag::Tent);
            canvas.fill_rect(
                left + 2,
                top + 1,
                2,
                3,
                palette.canvas_light,
                LayerTag::Tent,
            );
            // Leather binding straps
            canvas.fill_rect(left + 6, top + 1, 1, 4, palette.wood_dark, LayerTag::Tent);
            canvas.fill_rect(left + 12, top + 1, 1, 4, palette.wood_dark, LayerTag::Tent);
            // Subtle dark outline base
            canvas.draw_line(left, base_y, left + 17, base_y, outline, LayerTag::Tent);
        }
        CampTier::PupTent => {
            // Classic pitched A-frame canvas tent (28x18)
            let height = 16;
            let half_w = 13;
            // Wooden ridge pole tip
            canvas.fill_rect(
                cx,
                base_y - height - 2,
                1,
                3,
                palette.wood_mid,
                LayerTag::Tent,
            );
            for dy in 0..=height {
                let row_y = base_y - height + dy;
                let span = (dy * half_w) / height;
                // Left shadow slope
                for dx in -span..=0 {
                    let shade = if dx == -span {
                        outline
                    } else if dx < -span / 2 {
                        palette.canvas_dark
                    } else {
                        palette.canvas_mid
                    };
                    canvas.set(cx + dx, row_y, shade, LayerTag::Tent);
                }
                // Right fire-facing slope
                for dx in 1..=span {
                    let shade = if dx == span {
                        outline
                    } else if dx > span - 3 {
                        palette.canvas_light
                    } else {
                        palette.canvas_mid
                    };
                    canvas.set(cx + dx, row_y, shade, LayerTag::Tent);
                }
            }
            // Accent stripe near base hem
            canvas.draw_line(
                cx - 10,
                base_y - 2,
                cx + 10,
                base_y - 2,
                accent,
                LayerTag::Tent,
            );
            // Dark triangular tent doorway glowing warmly inside
            let door_h = 9;
            for dy in 0..door_h {
                let row_y = base_y - door_h + 1 + dy;
                let dw = (dy * 4) / door_h;
                for dx in -dw..=dw {
                    let col = if dx > 0 { interior_warm } else { interior_dark };
                    canvas.set(cx + 2 + dx, row_y, col, LayerTag::Tent);
                }
            }
            // Stakes
            canvas.fill_rect(
                cx - half_w - 1,
                base_y - 1,
                1,
                2,
                palette.wood_dark,
                LayerTag::Tent,
            );
            canvas.fill_rect(
                cx + half_w + 1,
                base_y - 1,
                1,
                2,
                palette.wood_dark,
                LayerTag::Tent,
            );
        }
        CampTier::AdventurerTent => {
            // Reinforced ridge-beam RPG tent (32x21)
            let height = 19;
            let top_y = base_y - height;
            // Side wall + sloped roof ridge
            for dy in 0..=height {
                let row_y = top_y + dy;
                let left_x = cx - 8 - (dy * 8) / height;
                let right_x = cx + 6 + (dy * 10) / height;
                let ridge_x = cx + 4;
                for px in left_x..=right_x {
                    let color = if px == left_x || px == right_x || dy == 0 {
                        outline
                    } else if px < ridge_x - 3 {
                        palette.canvas_dark
                    } else if px < ridge_x {
                        palette.canvas_mid
                    } else if px > right_x - 3 {
                        palette.canvas_light
                    } else {
                        palette.canvas_mid.lerp(palette.canvas_light, 110)
                    };
                    canvas.set(px, row_y, color, LayerTag::Tent);
                }
            }
            // Ridge beam & accent trim
            canvas.draw_line(
                cx - 8,
                top_y + 1,
                cx + 6,
                top_y + 1,
                palette.wood_mid,
                LayerTag::Tent,
            );
            canvas.draw_line(
                cx - 14,
                base_y - 3,
                cx + 14,
                base_y - 3,
                accent,
                LayerTag::Tent,
            );
            // Open entrance facing right/front with warm interior lantern bounce
            for dy in 0..11 {
                let row_y = base_y - 10 + dy;
                let dw = 1 + (dy * 4) / 11;
                for dx in -dw..=dw {
                    let col = if dy > 6 { interior_warm } else { interior_dark };
                    canvas.set(cx + 5 + dx, row_y, col, LayerTag::Tent);
                }
            }
            // Rolled back doorway flap trim
            canvas.draw_line(cx + 5, base_y - 11, cx + 10, base_y, accent, LayerTag::Tent);
            canvas.draw_line(cx + 4, base_y - 11, cx, base_y, outline, LayerTag::Tent);
            // Guy lines & wooden pegs
            canvas.draw_line(
                cx - 15,
                base_y - 2,
                cx - 18,
                base_y,
                palette.wood_dark,
                LayerTag::Tent,
            );
            canvas.draw_line(
                cx + 15,
                base_y - 2,
                cx + 18,
                base_y,
                palette.wood_dark,
                LayerTag::Tent,
            );
        }
        CampTier::GuildPavilion => {
            // Grand peaked guild pavilion (29x25) with scalloped valance & crest finial
            let roof_h = 11;
            let wall_h = 13;
            let wall_top = base_y - wall_h;
            let apex_y = wall_top - roof_h;

            // Finial pole + gold orb
            canvas.fill_rect(cx, apex_y - 4, 1, 4, palette.wood_mid, LayerTag::Tent);
            let finial_col = if gold_crest {
                palette.fire.yellow
            } else {
                palette.stone_lit
            };
            canvas.fill_rect(cx - 1, apex_y - 4, 3, 2, finial_col, LayerTag::Tent);
            canvas.set(cx, apex_y - 5, palette.fire.core, LayerTag::Tent);

            // Peaked pavilion canopy roof (half-width 14 -> clean separation from lantern & banner)
            for dy in 0..=roof_h {
                let row_y = apex_y + dy;
                let span = 1 + (dy * 13) / roof_h;
                for dx in -span..=span {
                    let color = if dx == -span || dx == span {
                        outline
                    } else if (dx + dy).rem_euclid(6) == 0 {
                        accent
                    } else if dx < -2 {
                        palette.canvas_dark
                    } else if dx < 4 {
                        palette.canvas_mid
                    } else {
                        palette.canvas_light
                    };
                    canvas.set(cx + dx, row_y, color, LayerTag::Tent);
                }
            }

            // Pavilion vertical walls
            for dy in 0..=wall_h {
                let row_y = wall_top + dy;
                for dx in -12..=12 {
                    let color = if dx == -12 || dx == 12 {
                        outline
                    } else if dx < -3 {
                        palette.canvas_dark
                    } else if dx < 4 {
                        palette.canvas_mid
                    } else {
                        palette.canvas_light
                    };
                    canvas.set(cx + dx, row_y, color, LayerTag::Tent);
                }
            }

            // Scalloped decorative valance trim
            for dx in -13..=13 {
                let drop = i32::from((dx + 13) % 4 < 2);
                canvas.set(cx + dx, wall_top, accent, LayerTag::Tent);
                canvas.set(cx + dx, wall_top + 1 + drop, accent, LayerTag::Tent);
                if gold_crest && (dx + 13) % 4 == 1 {
                    canvas.set(cx + dx, wall_top + 1, palette.fire.gold, LayerTag::Tent);
                }
            }

            // Grand draped pavilion entrance with warm hearth-lit glow
            canvas.fill_rect(cx + 1, base_y - 10, 8, 11, interior_dark, LayerTag::Tent);
            canvas.fill_rect(cx + 3, base_y - 7, 5, 8, interior_warm, LayerTag::Tent);
            canvas.draw_line(cx + 1, base_y - 10, cx + 1, base_y, accent, LayerTag::Tent);
            canvas.draw_line(cx + 8, base_y - 10, cx + 8, base_y, accent, LayerTag::Tent);
            // Tiny golden crest emblem on canopy peak
            if gold_crest {
                canvas.fill_rect(cx - 1, apex_y + 5, 3, 3, palette.fire.gold, LayerTag::Tent);
                canvas.set(cx, apex_y + 6, palette.fire.core, LayerTag::Tent);
            }
        }
    }
}

/// Draws the animated fluttering guild banner pole (`base_y` bottom) with `primary` and `trim` colors.
///
/// Pennant cloth ripples smoothly with period `6` frames (6 wave cycles per `36`-frame loop).
pub fn draw_banner(
    canvas: &mut Canvas,
    pole_x: i32,
    base_y: i32,
    primary: Rgba8,
    trim: Rgba8,
    gold_finial: bool,
    frame: usize,
) {
    let top_y = base_y - 27;
    let pole_dark = Rgba8::rgb(46, 33, 28);
    let pole_light = Rgba8::rgb(112, 82, 58);

    // Pole & finial (raised cleanly above hero headgear)
    canvas.fill_rect(pole_x, top_y, 1, 28, pole_dark, LayerTag::Prop);
    canvas.fill_rect(pole_x + 1, top_y + 1, 1, 27, pole_light, LayerTag::Prop);
    let finial = if gold_finial {
        Rgba8::rgb(255, 224, 96)
    } else {
        Rgba8::rgb(176, 188, 204)
    };
    canvas.fill_rect(pole_x, top_y - 2, 2, 2, finial, LayerTag::Prop);
    canvas.set(pole_x, top_y - 3, Rgba8::rgb(255, 252, 224), LayerTag::Prop);

    // Animated swallowtail pennant flying right (width 8, height 8, period 6)
    let phase = frame % 6;
    let primary_dark = primary.lerp(pole_dark, 90);
    let primary_light = primary.lerp(Rgba8::rgb(255, 248, 220), 65);

    for col in 0..8_i32 {
        let wave_idx = (col as usize + phase) % 6;
        let dy_wave: i32 = match wave_idx {
            0 | 1 => 0,
            2 | 3 => 1,
            _ => -1,
        };
        // Swallowtail notch at the trailing right edge
        let top_row = i32::from(col >= 6);
        let bot_row = if col >= 6 { 6 } else { 7 };
        for row in top_row..=bot_row {
            if col == 7 && (3..=4).contains(&row) {
                continue;
            }
            let py = top_y + 2 + row + if col >= 2 { dy_wave } else { 0 };
            let px = pole_x + 2 + col;
            let color = if row == top_row || row == bot_row {
                trim
            } else if col == 3 || col == 4 {
                if row == 3 || row == 4 {
                    trim
                } else {
                    primary_light
                }
            } else if wave_idx == 2 || wave_idx == 3 {
                primary_dark
            } else {
                primary
            };
            canvas.set(px, py, color, LayerTag::Prop);
        }
    }
}

/// Draws the wooden/iron-banded treasure chest (closed or open with golden glint).
pub fn draw_treasure_chest(
    canvas: &mut Canvas,
    x: i32,
    base_y: i32,
    open: bool,
    star_glint: bool,
    palette: &ScenePalette,
    frame: usize,
) {
    let outline = palette.fire.char_wood;
    let top = base_y - 10;

    // Chest base box (14x7)
    canvas.fill_rect(x, top + 4, 14, 7, outline, LayerTag::Prop);
    canvas.fill_rect(x + 1, top + 5, 12, 5, palette.wood_mid, LayerTag::Prop);
    canvas.fill_rect(x + 1, top + 8, 12, 2, palette.wood_dark, LayerTag::Prop);
    // Vertical iron reinforcement bands
    canvas.fill_rect(x + 2, top + 5, 1, 5, palette.stone_mid, LayerTag::Prop);
    canvas.fill_rect(x + 11, top + 5, 1, 5, palette.stone_mid, LayerTag::Prop);
    // Gold lock clasp
    canvas.fill_rect(x + 6, top + 5, 2, 3, palette.fire.gold, LayerTag::Prop);
    canvas.set(x + 6, top + 5, palette.fire.yellow, LayerTag::Prop);

    if open {
        // Raised open lid angled back
        canvas.fill_rect(x + 1, top - 1, 12, 4, outline, LayerTag::Prop);
        canvas.fill_rect(x + 2, top, 10, 2, palette.wood_dark, LayerTag::Prop);
        canvas.fill_rect(x + 2, top, 1, 2, palette.stone_mid, LayerTag::Prop);
        canvas.fill_rect(x + 11, top, 1, 2, palette.stone_mid, LayerTag::Prop);
        // Overflowing gold treasure pile
        canvas.fill_rect(x + 2, top + 3, 10, 2, palette.fire.gold, LayerTag::Prop);
        canvas.fill_rect(x + 4, top + 2, 6, 2, palette.fire.yellow, LayerTag::Prop);
        canvas.set(x + 5, top + 2, palette.fire.core, LayerTag::Prop);
        canvas.set(x + 8, top + 3, palette.fire.core, LayerTag::Prop);
    } else {
        // Curved closed chest lid
        canvas.fill_rect(x + 1, top + 1, 12, 4, outline, LayerTag::Prop);
        canvas.fill_rect(x + 2, top + 2, 10, 2, palette.wood_light, LayerTag::Prop);
        canvas.fill_rect(x + 2, top + 2, 1, 2, palette.stone_lit, LayerTag::Prop);
        canvas.fill_rect(x + 11, top + 2, 1, 2, palette.stone_lit, LayerTag::Prop);
    }

    // Periodic star/treasure sparkle on high-star accounts (period 12)
    let glint_phase = frame % 12;
    if star_glint && glint_phase < 4 {
        let sx = x + 7;
        let sy = if open { top } else { top + 1 };
        canvas.set(sx, sy, palette.fire.core, LayerTag::Prop);
        if glint_phase == 1 || glint_phase == 2 {
            canvas.set(sx - 1, sy, palette.fire.yellow, LayerTag::Prop);
            canvas.set(sx + 1, sy, palette.fire.yellow, LayerTag::Prop);
            canvas.set(sx, sy - 1, palette.fire.yellow, LayerTag::Prop);
            canvas.set(sx, sy + 1, palette.fire.yellow, LayerTag::Prop);
        }
    }
}

/// Draws a class-themed wooden weapon/tool rack (`12x16`).
pub fn draw_weapon_rack(
    canvas: &mut Canvas,
    x: i32,
    base_y: i32,
    hero_class: HeroClass,
    palette: &ScenePalette,
) {
    let top = base_y - 14;
    // Wooden stand frame
    canvas.fill_rect(x + 1, top + 2, 2, 13, palette.wood_dark, LayerTag::Prop);
    canvas.fill_rect(x + 9, top + 2, 2, 13, palette.wood_dark, LayerTag::Prop);
    canvas.fill_rect(x, top + 5, 12, 2, palette.wood_mid, LayerTag::Prop);
    canvas.fill_rect(x, top + 11, 12, 2, palette.wood_mid, LayerTag::Prop);
    // Feet
    canvas.fill_rect(x, base_y, 3, 1, palette.fire.char_wood, LayerTag::Prop);
    canvas.fill_rect(x + 9, base_y, 3, 1, palette.fire.char_wood, LayerTag::Prop);

    // Class-flavored armaments resting on rack
    let accent = match hero_class {
        HeroClass::ForgeKnight => palette.fire.orange,
        HeroClass::ArcaneMage => palette.rune_glow,
        HeroClass::ShadowRanger => palette.foliage[3],
        HeroClass::SkyArtificer => palette.fire.gold,
        HeroClass::IronPaladin => palette.stone_lit,
        HeroClass::GuildCleric => palette.fire.yellow,
        HeroClass::WanderingBard => palette.wood_light,
    };

    // Left vertical weapon (blade / staff / bow)
    canvas.fill_rect(x + 4, top, 1, 13, palette.stone_lit, LayerTag::Prop);
    canvas.fill_rect(x + 3, top + 1, 3, 2, accent, LayerTag::Prop);
    // Right vertical weapon
    canvas.fill_rect(x + 7, top + 1, 1, 12, palette.stone_mid, LayerTag::Prop);
    canvas.fill_rect(x + 6, top + 2, 3, 2, palette.fire.gold, LayerTag::Prop);
}

/// Draws the veteran wrought-iron lantern post with swaying lantern glow.
pub fn draw_lantern_post(
    canvas: &mut Canvas,
    x: i32,
    base_y: i32,
    ornate: bool,
    palette: &ScenePalette,
    frame: usize,
) {
    let top = base_y - 23;
    let iron_dark = palette.stone_dark;
    let iron_mid = palette.stone_mid;

    // Vertical post + sturdy base
    canvas.fill_rect(x, top + 2, 2, 22, iron_dark, LayerTag::Prop);
    canvas.fill_rect(x + 1, top + 2, 1, 21, iron_mid, LayerTag::Prop);
    canvas.fill_rect(x - 1, base_y - 1, 4, 2, iron_dark, LayerTag::Prop);

    // Compact curved top hook reaching right toward camp (clears pavilion edge cleanly)
    canvas.fill_rect(x, top + 1, 5, 1, iron_dark, LayerTag::Prop);
    canvas.set(x + 1, top, iron_mid, LayerTag::Prop);
    canvas.set(x + 4, top + 2, iron_dark, LayerTag::Prop);
    if ornate {
        // Scrolled iron bracket detail for elder accounts
        canvas.set(x + 2, top + 3, iron_mid, LayerTag::Prop);
        canvas.set(x + 3, top + 2, iron_mid, LayerTag::Prop);
        canvas.set(x, top - 1, palette.fire.gold, LayerTag::Prop);
    }

    // Gently swaying lantern housing (period 18)
    let phase = frame % 18;
    let sway: i32 = match phase {
        3..=7 => 1,
        12..=16 => -1,
        _ => 0,
    };
    let lx = x + 2 + sway;
    let ly = top + 3;

    // Lantern cap & base
    canvas.fill_rect(lx, ly, 4, 1, iron_dark, LayerTag::Prop);
    canvas.fill_rect(lx, ly + 4, 4, 1, iron_dark, LayerTag::Prop);
    canvas.set(lx, ly + 1, iron_dark, LayerTag::Prop);
    canvas.set(lx + 3, ly + 1, iron_dark, LayerTag::Prop);
    canvas.set(lx, ly + 2, iron_dark, LayerTag::Prop);
    canvas.set(lx + 3, ly + 2, iron_dark, LayerTag::Prop);
    canvas.set(lx, ly + 3, iron_dark, LayerTag::Prop);
    canvas.set(lx + 3, ly + 3, iron_dark, LayerTag::Prop);

    // Warm flickering lantern flame inside glass (period 9)
    let bright = (frame % 9) < 5;
    let inner = if bright {
        palette.fire.core
    } else {
        palette.fire.yellow
    };
    canvas.fill_rect(lx + 1, ly + 1, 2, 3, palette.fire.gold, LayerTag::Fire);
    canvas.fill_rect(lx + 1, ly + 2, 2, 1, inner, LayerTag::Fire);
}

/// Draws the veteran carved runestone monolith (with pulsing glowing sigils when `glowing`).
pub fn draw_runestone(
    canvas: &mut Canvas,
    x: i32,
    base_y: i32,
    elder: bool,
    glowing: bool,
    palette: &ScenePalette,
    frame: usize,
) {
    let height = if elder { 26 } else { 21 };
    let top = base_y - height;
    let outline = palette.fire.char_wood;

    // Tapered carved stone monolith body
    for dy in 0..=height {
        let row_y = top + dy;
        let inset = if dy < 3 { 3 - dy } else { i32::from(dy < 6) };
        let left = x + inset;
        let right = x + 12 - inset;
        for px in left..=right {
            let color = if px == left || px == right || dy == 0 {
                outline
            } else if px <= left + 2 {
                palette.stone_lit
            } else if px >= right - 2 {
                palette.stone_dark
            } else {
                palette.stone_mid
            };
            canvas.set(px, row_y, color, LayerTag::Prop);
        }
    }

    // Weathered crack & mossy base accents
    canvas.set(x + 3, top + 6, palette.stone_dark, LayerTag::Prop);
    canvas.set(x + 9, top + 13, palette.stone_dark, LayerTag::Prop);
    canvas.fill_rect(x + 1, base_y - 2, 4, 2, palette.foliage[1], LayerTag::Prop);
    canvas.fill_rect(x + 8, base_y - 1, 4, 1, palette.foliage[2], LayerTag::Prop);

    // Carved ancient runes down the center column
    let pulse_t = {
        let angle = std::f32::consts::TAU * (frame % 18) as f32 / 18.0;
        0.5 + 0.5 * angle.sin()
    };
    let rune_color = if glowing {
        let mix = (130.0 + pulse_t * 125.0) as u8;
        palette.stone_dark.lerp(palette.rune_glow, mix)
    } else {
        palette.stone_dark
    };
    let rune_tag = if glowing {
        LayerTag::Fire
    } else {
        LayerTag::Prop
    };

    // Upper rune glyph
    let ry = top + 5;
    canvas.set(x + 6, ry, rune_color, rune_tag);
    canvas.set(x + 5, ry + 1, rune_color, rune_tag);
    canvas.set(x + 7, ry + 1, rune_color, rune_tag);
    canvas.set(x + 6, ry + 2, rune_color, rune_tag);
    canvas.set(x + 6, ry + 3, rune_color, rune_tag);

    // Middle rune glyph
    let my = ry + 6;
    canvas.set(x + 5, my, rune_color, rune_tag);
    canvas.set(x + 6, my + 1, rune_color, rune_tag);
    canvas.set(x + 7, my, rune_color, rune_tag);
    canvas.set(x + 6, my + 2, rune_color, rune_tag);
    canvas.set(x + 5, my + 3, rune_color, rune_tag);

    // Elder bonus third rune glyph
    if elder {
        let ly = my + 6;
        canvas.set(x + 6, ly, rune_color, rune_tag);
        canvas.set(x + 5, ly + 1, rune_color, rune_tag);
        canvas.set(x + 6, ly + 1, rune_color, rune_tag);
        canvas.set(x + 7, ly + 1, rune_color, rune_tag);
        canvas.set(x + 6, ly + 2, rune_color, rune_tag);
    }
}

/// Draws the weathered mossy log with shelf mushrooms (inactivity gap story touch).
pub fn draw_mossy_log(canvas: &mut Canvas, x: i32, base_y: i32, palette: &ScenePalette) {
    let outline = palette.fire.char_wood;
    let top = base_y - 5;

    // Horizontal fallen timber body (20x6)
    canvas.fill_rect(x + 1, top, 18, 6, outline, LayerTag::Prop);
    canvas.fill_rect(x + 2, top + 1, 16, 4, palette.wood_mid, LayerTag::Prop);
    canvas.fill_rect(x + 2, top + 3, 16, 2, palette.wood_dark, LayerTag::Prop);
    // Cut end-grain face on right side
    canvas.fill_rect(x + 17, top + 1, 2, 4, palette.wood_light, LayerTag::Prop);
    canvas.set(x + 18, top + 2, palette.wood_dark, LayerTag::Prop);
    // Bark texture notches
    canvas.draw_line(
        x + 4,
        top + 2,
        x + 8,
        top + 2,
        palette.wood_dark,
        LayerTag::Prop,
    );
    canvas.draw_line(
        x + 11,
        top + 3,
        x + 14,
        top + 3,
        palette.wood_dark,
        LayerTag::Prop,
    );

    // Lush moss blanket creeping across top
    canvas.fill_rect(x + 3, top, 6, 2, palette.foliage[1], LayerTag::Prop);
    canvas.fill_rect(x + 4, top, 4, 1, palette.foliage[2], LayerTag::Prop);
    canvas.fill_rect(x + 11, top, 4, 2, palette.foliage[1], LayerTag::Prop);
    canvas.set(x + 12, top, palette.foliage[2], LayerTag::Prop);

    // Three tiny cozy shelf mushrooms
    let mush_cap = Rgba8::rgb(236, 212, 168);
    let mush_stem = Rgba8::rgb(176, 152, 120);
    canvas.fill_rect(x + 6, top - 1, 2, 1, mush_cap, LayerTag::Prop);
    canvas.set(x + 6, top, mush_stem, LayerTag::Prop);
    canvas.fill_rect(x + 13, top - 1, 2, 1, mush_cap, LayerTag::Prop);
    canvas.set(x + 14, top, mush_stem, LayerTag::Prop);
    canvas.set(x + 9, top + 4, mush_cap, LayerTag::Prop);
}

/// Draws the iron cooking tripod & steaming cauldron spanning the fire pit.
pub fn draw_cooking_tripod(
    canvas: &mut Canvas,
    cx: i32,
    base_y: i32,
    palette: &ScenePalette,
    frame: usize,
) {
    let apex_y = base_y - 24;
    let iron_dark = palette.stone_dark;
    let iron_mid = palette.stone_mid;

    // Tall wide iron tripod legs framing the hearth outside the bright flame core
    canvas.draw_line(cx - 12, base_y, cx, apex_y, iron_dark, LayerTag::Prop);
    canvas.draw_line(cx + 12, base_y, cx, apex_y, iron_dark, LayerTag::Prop);
    canvas.draw_line(
        cx - 11,
        base_y,
        cx - 1,
        apex_y + 1,
        iron_mid,
        LayerTag::Prop,
    );
    // Apex lashing ring
    canvas.fill_rect(cx - 1, apex_y - 1, 3, 2, iron_mid, LayerTag::Prop);

    // Short iron suspension chain lifting kettle cleanly above the blaze core
    for dy in 1..=3 {
        let link = if dy % 2 == 0 { iron_mid } else { iron_dark };
        canvas.set(cx, apex_y + dy, link, LayerTag::Prop);
    }

    // Sleek cast-iron RPG kettle suspended high above the roaring fire core
    let pot_y = apex_y + 4;
    canvas.fill_rect(cx - 4, pot_y, 9, 1, iron_mid, LayerTag::Prop);
    canvas.fill_rect(cx - 3, pot_y + 1, 7, 3, iron_dark, LayerTag::Prop);
    canvas.fill_rect(
        cx - 2,
        pot_y + 4,
        5,
        1,
        palette.fire.coal_glow,
        LayerTag::Prop,
    );
    canvas.set(cx - 2, pot_y + 1, iron_mid, LayerTag::Prop);

    // Subtle rising soup steam wisps (period 9)
    let steam_phase = frame % 9;
    let s1_y = pot_y - 1 - (steam_phase as i32 / 3);
    let s2_y = pot_y - 1 - (((steam_phase + 4) % 9) as i32 / 3);
    canvas.blend(
        cx - 2 + i32::from(steam_phase >= 5),
        s1_y,
        palette.smoke_tint,
        130,
    );
    canvas.blend(
        cx + 2 - i32::from(steam_phase < 4),
        s2_y,
        palette.smoke_tint,
        120,
    );
}

// ============================================================================
// 3x5 BITMAP PIXEL FONT (Optional Retro RPG HUD Nameplate)
// ============================================================================

/// Returns 5 rows of 3-bit masks (`0b100`, `0b010`, `0b001`) for uppercase ASCII glyphs.
const fn glyph_3x5(ch: char) -> [u8; 5] {
    match ch {
        'A' => [0b010, 0b101, 0b111, 0b101, 0b101],
        'B' => [0b110, 0b101, 0b110, 0b101, 0b110],
        'C' => [0b011, 0b100, 0b100, 0b100, 0b011],
        'D' => [0b110, 0b101, 0b101, 0b101, 0b110],
        'E' => [0b111, 0b100, 0b110, 0b100, 0b111],
        'F' => [0b111, 0b100, 0b110, 0b100, 0b100],
        'G' => [0b011, 0b100, 0b101, 0b101, 0b011],
        'H' => [0b101, 0b101, 0b111, 0b101, 0b101],
        'I' => [0b111, 0b010, 0b010, 0b010, 0b111],
        'J' => [0b001, 0b001, 0b001, 0b101, 0b010],
        'K' => [0b101, 0b101, 0b110, 0b101, 0b101],
        'L' => [0b100, 0b100, 0b100, 0b100, 0b111],
        'M' => [0b101, 0b111, 0b111, 0b101, 0b101],
        'N' => [0b110, 0b101, 0b101, 0b101, 0b101],
        'O' | '0' => [0b111, 0b101, 0b101, 0b101, 0b111],
        'P' => [0b110, 0b101, 0b110, 0b100, 0b100],
        'Q' => [0b010, 0b101, 0b101, 0b111, 0b011],
        'R' => [0b110, 0b101, 0b110, 0b101, 0b101],
        'S' => [0b011, 0b100, 0b010, 0b001, 0b110],
        'T' => [0b111, 0b010, 0b010, 0b010, 0b010],
        'U' => [0b101, 0b101, 0b101, 0b101, 0b111],
        'V' => [0b101, 0b101, 0b101, 0b101, 0b010],
        'W' => [0b101, 0b101, 0b111, 0b111, 0b101],
        'X' => [0b101, 0b101, 0b010, 0b101, 0b101],
        'Y' => [0b101, 0b101, 0b010, 0b010, 0b010],
        'Z' => [0b111, 0b001, 0b010, 0b100, 0b111],
        '1' => [0b010, 0b110, 0b010, 0b010, 0b111],
        '2' => [0b110, 0b001, 0b010, 0b100, 0b111],
        '3' => [0b110, 0b001, 0b010, 0b001, 0b110],
        '4' => [0b101, 0b101, 0b111, 0b001, 0b001],
        '5' => [0b111, 0b100, 0b110, 0b001, 0b110],
        '6' => [0b011, 0b100, 0b111, 0b101, 0b111],
        '7' => [0b111, 0b001, 0b010, 0b010, 0b010],
        '8' => [0b111, 0b101, 0b111, 0b101, 0b111],
        '9' => [0b111, 0b101, 0b111, 0b001, 0b110],
        '.' => [0b000, 0b000, 0b000, 0b000, 0b010],
        '·' => [0b000, 0b000, 0b010, 0b000, 0b000],
        '-' => [0b000, 0b000, 0b111, 0b000, 0b000],
        ':' => [0b000, 0b010, 0b000, 0b010, 0b000],
        '/' => [0b001, 0b001, 0b010, 0b100, 0b100],
        '+' => [0b000, 0b010, 0b111, 0b010, 0b000],
        _ => [0b000, 0b000, 0b000, 0b000, 0b000],
    }
}

/// Draws uppercase ASCII text (`A-Z`, `0-9`, `.`, `-`, `·`, `:`, `/`, `+`, space) in crisp `3x5` pixel font.
pub fn draw_pixel_text(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    text: &str,
    color: Rgba8,
    shadow: Option<Rgba8>,
    tag: LayerTag,
) {
    let mut cursor_x = x;
    for ch in text.chars() {
        let upper = ch.to_ascii_uppercase();
        let bitmap = glyph_3x5(upper);
        for (row_idx, row_mask) in bitmap.iter().enumerate() {
            for col_idx in 0..3_i32 {
                let bit = (row_mask >> (2 - col_idx)) & 1;
                if bit == 1 {
                    let px = cursor_x + col_idx;
                    let py = y + row_idx as i32;
                    if let Some(sh) = shadow {
                        canvas.set(px + 1, py + 1, sh, tag);
                    }
                    canvas.set(px, py, color, tag);
                }
            }
        }
        cursor_x += 4;
    }
}

#[cfg(test)]
mod tests {
    use crate::canvas::{Canvas, LayerTag};
    use crate::model::{Biome, CampTier, HeroClass, PetKind, Season, Theme};
    use crate::palette::{Rgba8, class_palette, pet_palette, scene_palette};
    use crate::sprites::{
        PET_CAT_A, PET_CAT_B, PET_FALCON_A, PET_FALCON_B, PET_FERRIS_A, PET_FERRIS_B, PET_FOX_A,
        PET_FOX_B, PET_GOPHER_A, PET_GOPHER_B, PET_OWL_A, PET_OWL_B, PET_WOLF_A, PET_WOLF_B,
        draw_banner, draw_cooking_tripod, draw_hero, draw_lantern_post, draw_mossy_log, draw_pet,
        draw_pixel_text, draw_runestone, draw_shelter, draw_treasure_chest, draw_weapon_rack,
        hero_grid,
    };

    #[test]
    fn all_hero_grids_are_exact_16x20() {
        let classes = [
            HeroClass::ForgeKnight,
            HeroClass::ArcaneMage,
            HeroClass::ShadowRanger,
            HeroClass::SkyArtificer,
            HeroClass::IronPaladin,
            HeroClass::GuildCleric,
            HeroClass::WanderingBard,
        ];
        for class in classes {
            let grid = hero_grid(class);
            assert_eq!(grid.len(), 20);
            for (idx, row) in grid.iter().enumerate() {
                assert_eq!(row.len(), 16, "class {class:?} row {idx} width mismatch");
            }
        }
    }

    #[test]
    fn all_pet_grids_are_exact_12x10() {
        let grids = [
            &PET_FERRIS_A,
            &PET_FERRIS_B,
            &PET_OWL_A,
            &PET_OWL_B,
            &PET_FOX_A,
            &PET_FOX_B,
            &PET_GOPHER_A,
            &PET_GOPHER_B,
            &PET_WOLF_A,
            &PET_WOLF_B,
            &PET_FALCON_A,
            &PET_FALCON_B,
            &PET_CAT_A,
            &PET_CAT_B,
        ];
        for grid in grids {
            assert_eq!(grid.len(), 10);
            for row in grid {
                assert_eq!(row.len(), 12);
            }
        }
    }

    #[test]
    fn heroes_and_pets_draw_tagged_opaque_pixels() {
        let classes = [
            HeroClass::ForgeKnight,
            HeroClass::ArcaneMage,
            HeroClass::ShadowRanger,
            HeroClass::SkyArtificer,
            HeroClass::IronPaladin,
            HeroClass::GuildCleric,
            HeroClass::WanderingBard,
        ];
        let accent = Rgba8::rgb(240, 180, 50);

        for class in classes {
            let mut canvas = Canvas::new(40, 40);
            let pal = class_palette(class, Theme::Dark);
            draw_hero(&mut canvas, 10, 10, class, &pal, accent, 0, false);
            let hero_px = canvas
                .tags()
                .iter()
                .filter(|&&tag| tag == LayerTag::Hero)
                .count();
            assert!(
                hero_px >= 60,
                "class {class:?} drew too few pixels: {hero_px}"
            );

            let mut rest_canvas = Canvas::new(40, 40);
            draw_hero(&mut rest_canvas, 10, 10, class, &pal, accent, 29, true);
            assert!(rest_canvas.tags().contains(&LayerTag::Hero));

            let pet = class.default_pet();
            let mut pet_canvas = Canvas::new(30, 30);
            let pet_pal = pet_palette(pet, 0, Theme::Dark);
            draw_pet(&mut pet_canvas, 8, 8, pet, &pet_pal, 0);
            let pet_px = pet_canvas
                .tags()
                .iter()
                .filter(|&&tag| tag == LayerTag::Pet)
                .count();
            assert!(pet_px >= 25, "pet {pet:?} drew too few pixels: {pet_px}");
        }
    }

    #[test]
    fn hero_and_pet_animations_loop_seamlessly_at_36() {
        let pal = class_palette(HeroClass::ForgeKnight, Theme::Dark);
        let accent = Rgba8::rgb(120, 200, 255);
        let mut h0 = Canvas::new(32, 32);
        let mut h36 = Canvas::new(32, 32);
        draw_hero(
            &mut h0,
            8,
            6,
            HeroClass::ForgeKnight,
            &pal,
            accent,
            0,
            false,
        );
        draw_hero(
            &mut h36,
            8,
            6,
            HeroClass::ForgeKnight,
            &pal,
            accent,
            36,
            false,
        );
        assert_eq!(h0, h36);

        let pet_pal = pet_palette(PetKind::FerrisCrab, 0, Theme::Dark);
        let mut p0 = Canvas::new(24, 24);
        let mut p36 = Canvas::new(24, 24);
        draw_pet(&mut p0, 6, 6, PetKind::FerrisCrab, &pet_pal, 0);
        draw_pet(&mut p36, 6, 6, PetKind::FerrisCrab, &pet_pal, 36);
        assert_eq!(p0, p36);
    }

    #[test]
    fn props_shelters_and_pixel_font_render_without_panics() {
        let pal = scene_palette(Theme::Dark, Season::Autumn, Biome::AutumnWoods);
        let accent = Rgba8::rgb(230, 120, 40);
        for tier in [
            CampTier::Bedroll,
            CampTier::PupTent,
            CampTier::AdventurerTent,
            CampTier::GuildPavilion,
        ] {
            let mut canvas = Canvas::new(160, 96);
            draw_shelter(&mut canvas, 32, 72, tier, &pal, accent, true);
            assert!(canvas.tags().contains(&LayerTag::Tent));
        }

        let mut canvas = Canvas::new(160, 96);
        draw_banner(&mut canvas, 44, 73, accent, pal.fire.gold, true, 3);
        draw_treasure_chest(&mut canvas, 111, 75, true, true, &pal, 1);
        draw_weapon_rack(&mut canvas, 143, 75, HeroClass::ForgeKnight, &pal);
        draw_lantern_post(&mut canvas, 10, 74, true, &pal, 4);
        draw_runestone(&mut canvas, 126, 73, true, true, &pal, 6);
        draw_mossy_log(&mut canvas, 17, 82, &pal);
        draw_cooking_tripod(&mut canvas, 80, 74, &pal, 2);
        draw_pixel_text(
            &mut canvas,
            8,
            86,
            "LV.12 FORGE KNIGHT · 42D",
            Rgba8::rgb(247, 234, 208),
            Some(Rgba8::rgb(18, 14, 24)),
            LayerTag::Prop,
        );
        assert!(canvas.tags().contains(&LayerTag::Prop));
    }
}
