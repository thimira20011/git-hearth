//! `24x30` animated RPG hero sprites for all seven classes.

use crate::canvas::{Canvas, LayerTag};
use crate::model::{FRAME_COUNT, HeroClass};
use crate::palette::{ClassPalette, Rgba8};

use super::assert_grid_width;

/// Native pixel width of every hero sprite grid.
pub(super) const HERO_W: usize = 24;
/// Native pixel height of every hero sprite grid.
pub(super) const HERO_H: usize = 30;
/// Row boundary dividing the breathing upper torso/head (`0..20`) from grounded legs (`20..30`).
const HERO_UPPER_ROWS: usize = 20;

const _: () = {
    assert_grid_width(&HERO_FORGE_KNIGHT, HERO_W);
    assert_grid_width(&HERO_ARCANE_MAGE, HERO_W);
    assert_grid_width(&HERO_SHADOW_RANGER, HERO_W);
    assert_grid_width(&HERO_SKY_ARTIFICER, HERO_W);
    assert_grid_width(&HERO_IRON_PALADIN, HERO_W);
    assert_grid_width(&HERO_GUILD_CLERIC, HERO_W);
    assert_grid_width(&HERO_WANDERING_BARD, HERO_W);
};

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
        b'T' => Some(palette.outline.lerp(palette.trim, 145)),
        b'g' => Some(palette.metal),
        b'G' => Some(palette.outline.lerp(palette.metal, 128)),
        b'x' => Some(palette.detail),
        b'X' => Some(palette.detail.lerp(Rgba8::rgb(255, 255, 248), 160)),
        b'c' => Some(scarf_accent),
        b'C' => Some(palette.outline.lerp(scarf_accent, 150)),
        b'h' => Some(Rgba8::rgb(96, 58, 38)),
        b'u' => Some(Rgba8::rgb(156, 104, 62)),
        b'w' => Some(Rgba8::rgb(246, 243, 236)),
        b'f' => Some(Rgba8::rgb(255, 224, 112)),
        b'e' => Some(if blinking {
            palette.skin_shadow
        } else {
            palette.outline
        }),
        b'i' => Some(if blinking {
            palette.skin
        } else {
            Rgba8::rgb(246, 244, 240)
        }),
        b'b' => Some(palette.outline.lerp(palette.primary_dark, 96)),
        _ => None,
    }
}

// ============================================================================
// 24x30 HERO SPRITES (Facing RIGHT toward the campfire)
// Upper body rows 0..20 breathe gently (+1px on exhale); lower legs 20..30 stay grounded.
// ============================================================================

/// Rust — Forge Knight: horned copper-steel helm, glowing visor, heavy pauldrons, forge hammer.
const HERO_FORGE_KNIGHT: [&str; HERO_H] = [
    "....oo..........oo......",
    "...owgo..oooo..ogwo.....",
    "...oggooomllmoooggo.....",
    "....oogdmmllmmtgoo......",
    ".....odmmmllmmtdo.......",
    ".....ogGoooooooGo.ooooo.",
    ".....ogGoxxffxoGoogGggGo",
    ".....ogGoxxxxxoGoogtffgo",
    "......ooGGGGGGoo.ogtffgo",
    "....ooooccccccoooogGggGo",
    "...odmloCCCCCCmlo.ooooo.",
    "..odmllodmmllmmllo.oho..",
    "..odmllodmmttmmllo.ouo..",
    ".ooddmmoodmffmmlloooho..",
    ".ooddmmoodmttmmllggGuo..",
    ".odddmmoodmmmllmlggGho..",
    ".odddmmooccccccllooouo..",
    ".odddmmoogGffGGgoo.oho..",
    "..oodmmo.odmllmdo..ouo..",
    "..ooddmo.odmllmdo..oho..",
    "...oodo.odmmllmdo..ouo..",
    "....oo.oGgo..oGgo..oho..",
    ".......oGgo..oGgo..ouo..",
    ".......oglo..oglo..oho..",
    ".......oGgo..oGgo..ouo..",
    ".......oGgo..oGgo..oho..",
    "......oGGgo..oGGgo.ouo..",
    "......obggo..obggo.oho..",
    "......obggo..obggo.ogo..",
    ".......oooo...oooo.ooo..",
];

/// Python — Arcane Mage: tall crooked wide-brimmed wizard hat, sage beard, starry robes, orb staff.
const HERO_ARCANE_MAGE: [&str; HERO_H] = [
    ".......ooo..............",
    "......odmlo.............",
    ".....odmmllo............",
    ".....odmmmllo......ooo..",
    "......odmmlllo....oxXxo.",
    ".....odmmtmmllo..oxXfXxo",
    "....ootttftttloo.oxXwXxo",
    "..oooodmmllmmlloo.oxXxo.",
    ".oooooooooooooooo.oohoo.",
    ".....ohksieseso....oho..",
    ".....ohkssessso....ouo..",
    "......ohwwwwwo.....oho..",
    "......oocwwwcco....ouo..",
    "....ooodmcccmloo..ooho..",
    "...odmmdmmllmmlooosuuo..",
    "..odmmmdmmttmmllooshho..",
    "..odmmmdmmllmmlo...ouo..",
    ".odddmmdmmllmmlo...oho..",
    ".odddmmocccccclo...ouo..",
    ".odddmmodmffmmlo...oho..",
    "..oodmmodmmllmlo...ouo..",
    "...odmmmdmmtlmlo...oho..",
    "...odmmmdmmllmlo...ouo..",
    "...odmmmdmmllmlo...oho..",
    "...odmttdmmllmlo...ouo..",
    "...odmmmdmmllmlo...oho..",
    "...odtttftttttlo...ouo..",
    "...oodmmmmmmmllo...oho..",
    "....oobbo..obboo...ouo..",
    ".....ooo....ooo....ooo..",
];

/// JS/TS — Shadow Ranger: swept woodland hood, arrow quiver, accent scarf, tall recurve longbow.
const HERO_SHADOW_RANGER: [&str; HERO_H] = [
    "........................",
    "......ooooo.............",
    "....oodmmlloo...........",
    "...odmmmmmmllo..........",
    "..odmmdmmmmlllo..ooo....",
    ".owwooodmmllmlo.oghuo...",
    ".owtooohksieseso.g.ouo..",
    "..ohuoodkssessso.g..ouo.",
    "..ohuuodkssssso..g..oho.",
    "...ohuooocccccoo.g..ouo.",
    "..oCCooodCCCCCoo.g..oho.",
    ".ocCoodmmhllmmlo.g..ouo.",
    "..ooodmmdmhllmlo.g..oho.",
    "..odmmmdmmhllmloog..ouo.",
    ".odmmmddmmllhmllmwuushgo",
    ".odddmmdmmllmmlo.g..oho.",
    "..oodmmoocccccoo.g..ouo.",
    "...oodmoohhthhho.g..oho.",
    "....ooodmmdmllmo.g..ouo.",
    "......odmmdmllmo.g.ouo..",
    "......odmmo.ommo.g.oho..",
    "......odmo..ommo.gohuo..",
    "......odmo..ommo..ooo...",
    "......ohho..ohho........",
    "......ohuo..ohuo........",
    "......obbo..obbo........",
    "......obbo..obbo........",
    ".....oobbo..obboo.......",
    ".....obboo..obboo.......",
    "......ooo....ooo........",
];

/// Go — Sky Artificer: cyan aviator goggles, collared teal coat, bandolier, brass wrench & compass.
const HERO_SKY_ARTIFICER: [&str; HERO_H] = [
    "........................",
    "......oo.ooo............",
    ".....ohhuuhhoo..........",
    "....ohhhhuuhhho.........",
    "....ootttotttto.........",
    "...ohtxXtotxXto.........",
    "....ootttotttto..oo..oo.",
    ".....ohksieseso.otTootTo",
    ".....ohkssessso.otT..tTo",
    "......okssssso...otttto.",
    ".....ooccccccoo...otTo..",
    "...ooodCCCCCCdoo..otTo..",
    "..odmmdmhllmmlloo.otTo..",
    "..odmmdmmhllmmllooofto..",
    ".odmmmdmmmhllmmlssstto..",
    ".odmmmdmmllhmmlosssTto..",
    ".odddmmdmmffmmlo..otTo..",
    "..oodmmoohhthhho..otTo..",
    "..oodmmodmmffmlo..otTo..",
    "...oodmodmmllmlo.ootToo.",
    "....ooodmmo.ommo.otxXto.",
    "......odmo..ommo.ootToo.",
    "......odmo..ommo...oo...",
    "......odmo..ommo........",
    "......ohho..ohho........",
    "......ohuo..ohuo........",
    "......obbo..obbo........",
    ".....oobbo..obboo.......",
    ".....obboo..obboo.......",
    "......ooo....ooo........",
];

/// C/C++ — Iron Paladin: crimson-plumed steel greathelm, tabard, gleaming sword & kite shield.
const HERO_IRON_PALADIN: [&str; HERO_H] = [
    ".....ooooo..............",
    "...ootttttto.......o....",
    "..otTTtttTto......oxo...",
    "..oTToogxxgoo....ogxo...",
    "...ooogGxxxgGo...ogxo...",
    ".....ogGoooogGo..ogxo...",
    ".....ogGxoxxgGo..ogxo...",
    ".....ogGxoxxgGo..ogxo...",
    "......ogGxxgGo...ogxo...",
    ".....ooGGGGGGoo.ooffoo..",
    "...oogxxmttmxxgooottoo..",
    "..ocCogmttftmggoogxxxxgo",
    "..ocCogmttftmggogxttftxo",
    ".ocCCogmttftmggogxttftxo",
    ".ocCCogmffffmggogxffffxo",
    ".oCCCogmttftmggogxttftxo",
    ".oCCCogmttftmggogxttftxo",
    "..oCCoGggffggGgo.oxttxo.",
    "..ooCo.omttftmo..oxftxo.",
    "...oo..omttftmo...oxxo..",
    ".......ogttftgo....oo...",
    ".......oGgo.oGgo........",
    ".......ogxo.ogxo........",
    ".......oGgo.oGgo........",
    ".......oGgo.oGgo........",
    ".......ogxo.ogxo........",
    "......oGGgo.oGGgo.......",
    "......obggo.obggo.......",
    "......obggo.obggo.......",
    ".......ooo...ooo........",
];

/// Java/Kotlin — Guild Cleric: hooded violet-and-gold mantle, serene face, glowing sun-mace.
const HERO_GUILD_CLERIC: [&str; HERO_H] = [
    "........................",
    "......oooooo............",
    "....oodmmllloo..........",
    "...odmmtfftmmlo.....o...",
    "...odmmllmmlllo....oxo..",
    "..odmmoossssooo..ootxtoo",
    "..odmmohksieseso.oxfXfxo",
    "..odmmohkssessso.oxXXXxo",
    "..odmmo.oksssso..ootxtoo",
    "...oodmoocccccoo...oxo..",
    "...odmmdmCxtxCmlo..ogo..",
    "..odmmmdmCxtxCmlo..oto..",
    "..odmmmdmCxtxCmlo..ogo..",
    ".odmmmmdmCxtxCmloo.oto..",
    ".odmmmmdmCxfxCmlossggo..",
    ".odddmmdmCxtxCmlossgto..",
    ".odddmmdmCxtxCmlo..ogo..",
    "..oodmmooccccccoo..oto..",
    "..oodmmodmxfxmmlo..ogo..",
    "...odmmdmCxtxCmlo..oto..",
    "...odmmdmCxtxCmlo..ogo..",
    "...odmmdmCxtxCmlo..oto..",
    "...odmmdmCxtxCmlo..ogo..",
    "...odmmdmCxtxCmlo..oto..",
    "...odmmdmCxfxCmlo..ogo..",
    "...odmmdmmllmmllo..oto..",
    "...odtxxxfxxxxtlo..ogo..",
    "...oodmmmmmmmmllo..oto..",
    "....oobbo..obboo...ogo..",
    ".....ooo....ooo....ooo..",
];

/// Default/Other — Wandering Bard: feathered minstrel cap, emerald vest, pear-body wooden lute.
const HERO_WANDERING_BARD: [&str; HERO_H] = [
    "..............ooo.......",
    ".............otfwwo.....",
    "......oooo..otftoo......",
    "....oodmmllootto........",
    "...odmmmmmmllto.........",
    "..ooodmmllmmlloo........",
    "....ohhuuuhhhoo.........",
    ".....ohksieseso.........",
    ".....ohkssessso.........",
    "......okssssso..........",
    ".....ooccccccoo.....ooo.",
    "...ooodCwwwwCdoo...ohto.",
    "..odmmdmmllmmloo..ohuo..",
    "..odmmdmmllmloo..osuo...",
    ".odmmmdmmlllooo.ohuo....",
    ".odmmmdmmlouxxuuuo......",
    ".odddmmdmouxwoxxuo......",
    ".odddmmdmouxxxswuo......",
    "..oodmmdmouxxxxuo.......",
    "...oodmmdmoooooo........",
    "....ooodmmdmllmo........",
    "......odmo..ommo........",
    "......odmo..ommo........",
    "......odmo..ommo........",
    "......ohho..ohho........",
    "......ohuo..ohuo........",
    "......obbo..obbo........",
    ".....oobbo..obboo.......",
    ".....obboo..obboo.......",
    "......ooo....ooo........",
];

/// Returns the static `24x30` sprite grid for a [`HeroClass`].
/// Returns the static `24x30` sprite grid for a [`HeroClass`].
pub(super) const fn hero_grid(hero_class: HeroClass) -> &'static [&'static str; HERO_H] {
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

/// Draws the animated `24x30` hero sprite at top-left `(x, y)` facing right toward the fire.
///
/// Breathing cycles smoothly with period `12` frames (2 breaths per `24`-frame loop),
/// cape hem flutters gently on period `8`, eyes blink naturally on frame `19`, and when
/// `resting` is `true` the hero settles calmly onto a camp rock beside the hearth.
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
    let f = frame % FRAME_COUNT;
    let breath_dy = i32::from((f % 12) >= 6);
    let cape_shift = if (f % 8) < 4 { 0 } else { -1 };
    let blinking =
        f == 19 && !matches!(hero_class, HeroClass::ForgeKnight | HeroClass::IronPaladin);

    let grid = hero_grid(hero_class);

    if resting {
        // Seated peaceful silhouette: draw a sturdy camp boulder beneath the hero
        // and settle the upper torso lower with folded knees facing the warm coals.
        let seat_y = y + 21;
        let rock_dark = palette.outline;
        let rock_mid = palette.outline.lerp(palette.metal, 96);
        let rock_lit = palette.outline.lerp(palette.metal, 152);
        canvas.fill_rect(x + 2, seat_y + 2, 14, 6, rock_mid, LayerTag::Prop);
        canvas.fill_rect(x + 3, seat_y + 1, 12, 1, rock_lit, LayerTag::Prop);
        canvas.fill_rect(x + 3, seat_y, 12, 1, rock_dark, LayerTag::Prop);
        canvas.fill_rect(x + 2, seat_y + 8, 14, 1, rock_dark, LayerTag::Prop);
        canvas.fill_rect(x + 1, seat_y + 2, 1, 6, rock_dark, LayerTag::Prop);
        canvas.fill_rect(x + 16, seat_y + 2, 1, 6, rock_dark, LayerTag::Prop);

        // Seated upper body lowered onto the rock
        let rest_y = y + 4 + breath_dy;
        for (row_idx, row) in grid.iter().take(HERO_UPPER_ROWS).enumerate() {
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
        // Folded seated knees + boots resting forward toward the hearth
        let knee_y = y + 23;
        let boot_col = palette.outline.lerp(palette.primary_dark, 96);
        canvas.fill_rect(x + 7, knee_y, 10, 3, palette.primary_dark, LayerTag::Hero);
        canvas.fill_rect(x + 8, knee_y, 8, 1, palette.primary_mid, LayerTag::Hero);
        canvas.draw_line(
            x + 7,
            knee_y - 1,
            x + 16,
            knee_y - 1,
            palette.outline,
            LayerTag::Hero,
        );
        canvas.fill_rect(x + 13, knee_y + 3, 5, 3, boot_col, LayerTag::Hero);
        canvas.draw_line(
            x + 13,
            knee_y + 6,
            x + 18,
            knee_y + 6,
            palette.outline,
            LayerTag::Hero,
        );
        canvas.set(x + 18, knee_y + 5, palette.outline, LayerTag::Hero);
        return;
    }

    // Standing idle: draw grounded lower legs (20..30) first, then breathing upper body (0..20)
    // on top so exhale (+1px) overlaps the waist seamlessly with zero pixel seam.
    for (row_idx, row) in grid.iter().enumerate().skip(HERO_UPPER_ROWS) {
        let py = y + row_idx as i32;
        for (col_idx, byte) in row.bytes().enumerate() {
            if byte == b'.' || byte == b' ' {
                continue;
            }
            if let Some(color) = resolve_hero_glyph(byte, palette, scarf_accent, blinking) {
                canvas.set(x + col_idx as i32, py, color, LayerTag::Hero);
            }
        }
    }

    for (row_idx, row) in grid.iter().take(HERO_UPPER_ROWS).enumerate() {
        let py = y + row_idx as i32 + breath_dy;
        for (col_idx, byte) in row.bytes().enumerate() {
            if byte == b'.' || byte == b' ' {
                continue;
            }
            // Subtle trailing cape/scarf flutter on left edge (cols 0..=4, rows 10..=19)
            let flutter_dx = if (10..=19).contains(&row_idx) && col_idx <= 4 {
                cape_shift
            } else {
                0
            };
            if let Some(color) = resolve_hero_glyph(byte, palette, scarf_accent, blinking) {
                canvas.set(x + col_idx as i32 + flutter_dx, py, color, LayerTag::Hero);
            }
        }
    }

    // Subtle animated magic/metal sparkle on hero's signature weapon (period 6, divides 24)
    let pulse = (f % 6) < 3;
    if pulse {
        match hero_class {
            HeroClass::ArcaneMage => {
                canvas.set(
                    x + 20,
                    y + 6 + breath_dy,
                    Rgba8::rgb(255, 255, 248),
                    LayerTag::Hero,
                );
                canvas.set(
                    x + 20,
                    y + 5 + breath_dy,
                    Rgba8::rgb(170, 246, 255),
                    LayerTag::Hero,
                );
            }
            HeroClass::GuildCleric => {
                canvas.set(
                    x + 20,
                    y + 6 + breath_dy,
                    Rgba8::rgb(255, 254, 224),
                    LayerTag::Hero,
                );
                canvas.set(
                    x + 20,
                    y + 7 + breath_dy,
                    Rgba8::rgb(255, 236, 130),
                    LayerTag::Hero,
                );
            }
            HeroClass::ForgeKnight => {
                canvas.set(
                    x + 20,
                    y + 7 + breath_dy,
                    Rgba8::rgb(255, 244, 170),
                    LayerTag::Hero,
                );
            }
            HeroClass::SkyArtificer => {
                canvas.set(x + 20, y + 20, Rgba8::rgb(220, 252, 255), LayerTag::Hero);
            }
            HeroClass::IronPaladin => {
                canvas.set(
                    x + 19,
                    y + 4 + breath_dy,
                    Rgba8::rgb(255, 255, 250),
                    LayerTag::Hero,
                );
            }
            HeroClass::ShadowRanger | HeroClass::WanderingBard => {}
        }
    }
}
