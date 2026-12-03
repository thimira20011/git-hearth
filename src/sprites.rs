//! Compile-time 16-bit pixel sprites (`24x30` heroes, `18x15` pets, shelters, props, and `3x5` font).

use crate::canvas::{Canvas, LayerTag};
use crate::model::{CampTier, FRAME_COUNT, HeroClass, PetKind};
use crate::palette::{ClassPalette, PetPalette, Rgba8, ScenePalette};

/// Native pixel width of every hero sprite grid.
const HERO_W: usize = 24;
/// Native pixel height of every hero sprite grid.
const HERO_H: usize = 30;
/// Row boundary dividing the breathing upper torso/head (`0..20`) from grounded legs (`20..30`).
const HERO_UPPER_ROWS: usize = 20;

/// Native pixel width of every companion pet sprite grid.
const PET_W: usize = 18;
/// Native pixel height of every companion pet sprite grid.
const PET_H: usize = 15;

/// Compile-time invariant ensuring every ASCII sprite row matches its exact expected width.
const fn assert_grid_width<const H: usize>(rows: &[&str; H], expected_w: usize) {
    let mut idx = 0;
    while idx < H {
        assert!(rows[idx].len() == expected_w);
        idx += 1;
    }
}

const _: () = {
    assert_grid_width(&HERO_FORGE_KNIGHT, HERO_W);
    assert_grid_width(&HERO_ARCANE_MAGE, HERO_W);
    assert_grid_width(&HERO_SHADOW_RANGER, HERO_W);
    assert_grid_width(&HERO_SKY_ARTIFICER, HERO_W);
    assert_grid_width(&HERO_IRON_PALADIN, HERO_W);
    assert_grid_width(&HERO_GUILD_CLERIC, HERO_W);
    assert_grid_width(&HERO_WANDERING_BARD, HERO_W);
    assert_grid_width(&PET_FERRIS_A, PET_W);
    assert_grid_width(&PET_FERRIS_B, PET_W);
    assert_grid_width(&PET_OWL_A, PET_W);
    assert_grid_width(&PET_OWL_B, PET_W);
    assert_grid_width(&PET_FOX_A, PET_W);
    assert_grid_width(&PET_FOX_B, PET_W);
    assert_grid_width(&PET_GOPHER_A, PET_W);
    assert_grid_width(&PET_GOPHER_B, PET_W);
    assert_grid_width(&PET_WOLF_A, PET_W);
    assert_grid_width(&PET_WOLF_B, PET_W);
    assert_grid_width(&PET_FALCON_A, PET_W);
    assert_grid_width(&PET_FALCON_B, PET_W);
    assert_grid_width(&PET_CAT_A, PET_W);
    assert_grid_width(&PET_CAT_B, PET_W);
};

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

/// Resolves a semantic pet sprite glyph to its concrete [`Rgba8`] color.
#[inline]
fn resolve_pet_glyph(glyph: u8, palette: &PetPalette, blinking: bool) -> Option<Rgba8> {
    match glyph {
        b'o' => Some(palette.outline),
        b'd' => Some(palette.body_dark),
        b'm' => Some(palette.body_mid),
        b'l' => Some(palette.body_light),
        b'a' => Some(palette.accent),
        b'w' => Some(Rgba8::rgb(252, 249, 242)),
        b'p' => Some(Rgba8::rgb(236, 140, 144)),
        b'u' => Some(Rgba8::rgb(118, 78, 52)),
        b'U' => Some(Rgba8::rgb(68, 44, 34)),
        b'e' => Some(if blinking {
            palette.body_dark
        } else {
            palette.eye
        }),
        b'E' => Some(if blinking {
            palette.body_dark
        } else {
            Rgba8::rgb(252, 250, 242)
        }),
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
const fn hero_grid(hero_class: HeroClass) -> &'static [&'static str; HERO_H] {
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

// ============================================================================
// 18x15 PET SPRITES (Facing LEFT toward the campfire, 2-frame idle animations)
// ============================================================================

/// Rust — Ferris Crab (Frame A: pincers wide open; Frame B: claws snapped up & legs scuttled).
const PET_FERRIS_A: [&str; PET_H] = [
    "..................",
    ".o..o........o..o.",
    "olo.oo......oo.olo",
    "oloo.oo....oo.oolo",
    ".olmo.oo..oo.omlo.",
    "..olooew..weoolo..",
    "...oooolllloooo...",
    "..oollmlllmmlloo..",
    ".olllmllllmmllmlo.",
    "olmmmmmmmmmmmmmmdo",
    ".olmmmmmaammmmmdo.",
    "..oodddaaaaadddoo.",
    "..oo.oo.oo.oo.oo..",
    ".oo..o..oo..o..oo.",
    "..................",
];
const PET_FERRIS_B: [&str; PET_H] = [
    "..oo..........oo..",
    ".ollo........ollo.",
    "olmlo........olmlo",
    ".olmo..o..o..omlo.",
    "..olooew..weoolo..",
    "...oooolllloooo...",
    "..oollmlllmmlloo..",
    ".olllmllllmmllmlo.",
    "olmmmmmmmmmmmmmmdo",
    ".olmmmmmaammmmmdo.",
    "..oodddaaaaadddoo.",
    "...oo.oo..oo.oo...",
    "..oo..o....o..oo..",
    ".oo..oo....oo..oo.",
    "..................",
];

/// Python — Perched Horned Owl (Frame A: alert upright; Frame B: cozy wing ruffle).
const PET_OWL_A: [&str; PET_H] = [
    "....oo......oo....",
    "....oloo..oolo....",
    "....ollllllllo....",
    "...oloeEooEeolo...",
    "...oloeeooeeolo...",
    "...ollooaaooolo...",
    "...odllmaallmdo...",
    "..odmlllmlllmmdo..",
    "..odmllmdmllmmdo..",
    "..odmmllmllmmmdo..",
    "...odmllmdlmmdo...",
    "....ooddddddoo....",
    ".....oao..oao.....",
    "...ooUUUUUUUUoo...",
    "...oUuuuuuuuuUo...",
];
const PET_OWL_B: [&str; PET_H] = [
    "..................",
    "....oo......oo....",
    "....oloo..oolo....",
    "....ollllllllo....",
    "...oloeEooEeolo...",
    "...oloeeooeeolo...",
    "...ollooaaooolo...",
    "..oodllmaallmdoo..",
    ".odmmlllmlllmmdmo.",
    ".odmmllmdmllmmdmo.",
    "..oodmllmllmmdoo..",
    "....ooddddddoo....",
    ".....oao..oao.....",
    "...ooUUUUUUUUoo...",
    "...oUuuuuuuuuUo...",
];

/// JS/TS — Curled Red Fox (Frame A: fluffy white-tipped tail curled; Frame B: happy tail wag).
const PET_FOX_A: [&str; PET_H] = [
    "...oo...oo........",
    "...odo.odo........",
    "..olmololmo.......",
    "..olllllmmo...ooo.",
    ".olleEllmmdo.oaawo",
    "ooolellmmdo.oaaalo",
    ".ooaaallmdo.oaamlo",
    "..ooaammmdoo.ommlo",
    "....oaammmmooommmo",
    "...ooaammmmmmmmmmo",
    "...olammmmmmmmmdo.",
    "...olammmmmmmdmdo.",
    "...ooomdmmmdodmdo.",
    "....oodo.odoodddo.",
    ".....oo...oo.ooo..",
];
const PET_FOX_B: [&str; PET_H] = [
    "...oo...oo........",
    "...odo.odo.....ooo",
    "..olmololmo...oawo",
    "..olllllmmo..oaaao",
    ".olleEllmmdo.oaalo",
    "ooolellmmdo..oamlo",
    ".ooaaallmdo..ommlo",
    "..ooaammmdo..ommlo",
    "....oaammmmooommmo",
    "...ooaammmmmmmmmdo",
    "...olammmmmmmmmdo.",
    "...olammmmmmmdmdo.",
    "...ooomdmmmdodmdo.",
    "....oodo.odoodddo.",
    ".....oo...oo.ooo..",
];

/// Go — Cheerful Sky-Blue Gopher (Frame A: seated; Frame B: cheerful 1px hop).
const PET_GOPHER_A: [&str; PET_H] = [
    "..................",
    "..oo........oo....",
    ".olmooooooooolo...",
    "..oollllllllllo...",
    "..olooaaaooaaaoo..",
    "..oloeeaaoeeaaoo..",
    "..olooaaappaaaoo..",
    "..olmmllowwollmo..",
    "..olmmmlooolmmmo..",
    ".oolmmmmmmmmmmmoo.",
    ".olpmmmmmmmmmmpdo.",
    "..olmmmmmmmmmmmdo.",
    "...olmmmmmmmmmdo..",
    "...ooppo..ooppoo..",
    "....ooo....ooo....",
];
const PET_GOPHER_B: [&str; PET_H] = [
    "..oo........oo....",
    ".olmooooooooolo...",
    "..oollllllllllo...",
    "..olooaaaooaaaoo..",
    "..oloeeaaoeeaaoo..",
    "..olooaaappaaaoo..",
    "..olmmllowwollmo..",
    "..olmmmlooolmmmo..",
    ".oolmmmmmmmmmmmoo.",
    ".olpmmmmmmmmmmpdo.",
    "..olmmmmmmmmmmmdo.",
    "...olmmmmmmmmmdo..",
    "...ooppo..ooppoo..",
    "....ooo....ooo....",
    "..................",
];

/// C/C++ — Noble Timber Wolf (Frame A: alert ears; Frame B: ear twitch & bushy tail lift).
const PET_WOLF_A: [&str; PET_H] = [
    "....oo.oo.........",
    "....oloolo........",
    "...ollllmmo.......",
    "..oollEemmdo......",
    "oooollllmmdo......",
    ".oooaaalmmdoo.....",
    "...ooaaallmmdo....",
    "....oaaalmmmdo..oo",
    "....oaaammmmmdoolo",
    "....olammmmmmmmalo",
    "....olammmmmmmmalo",
    "....olmmmdmmmmmdo.",
    "....olmdodmmmdmdo.",
    "...oollo.ollloddo.",
    "....ooo...ooo.ooo.",
];
const PET_WOLF_B: [&str; PET_H] = [
    "...oo...oo........",
    "....olo.lo........",
    "...ollllmmo.......",
    "..oollEemmdo......",
    "oooollllmmdo......",
    ".oooaaalmmdoo.....",
    "...ooaaallmmdo..oo",
    "....oaaalmmmdo.oao",
    "....oaaammmmmdoalo",
    "....olammmmmmmmdo.",
    "....olammmmmmmmdo.",
    "....olmmmdmmmmmdo.",
    "....olmdodmmmdmdo.",
    "...oollo.ollloddo.",
    "....ooo...ooo.ooo.",
];

/// Java/Kotlin — Perched Peregrine Falcon (Frame A: sleek; Frame B: proud wing settle).
const PET_FALCON_A: [&str; PET_H] = [
    ".....ooooo........",
    "....odmmmmo.......",
    "..oooeEdmmdo......",
    ".oaaooldmmmdo.....",
    ".oaooallmmmdoo....",
    "....oallmmmddoo...",
    "....olldmmmdddo...",
    "....olllmmddddoo..",
    "....olldmmdddddo..",
    ".....ollmmdddddoo.",
    "......oommddddddo.",
    "......oaooaoooddo.",
    "....ooUUUUUUoooodo",
    "...oUUuuuuuuUUoo..",
    "...oooooooooooo...",
];
const PET_FALCON_B: [&str; PET_H] = [
    ".....ooooo........",
    "....odmmmmo.......",
    "..oooeEdmmdo......",
    ".oaaooldmmmdo.....",
    ".oaooallmmmdooo...",
    "....oallmmmddmdo..",
    "....olldmmmddddo..",
    "....olllmmdddddoo.",
    "....olldmmdddddo..",
    ".....ollmmdddddoo.",
    "......oommddddddo.",
    "......oaooaoooddo.",
    "....ooUUUUUUoooodo",
    "...oUUuuuuuuUUoo..",
    "...oooooooooooo...",
];

/// Default/Other — Cozy Camp Cat (Frame A: tail curved right; Frame B: tail swished upright).
const PET_CAT_A: [&str; PET_H] = [
    "..................",
    "..oo....oo........",
    "..opo..opo........",
    ".olmooooolo....oo.",
    ".ollllllllo...olmo",
    ".oleEllleElo...omo",
    ".olllppplllo...omo",
    "..olwwwwllo...ommo",
    "...olmmmmooo.ommo.",
    "..ollmmmmmmmoomo..",
    "..olllmmmmmmmmo...",
    "..olllmmmmmmmdo...",
    "..oollmmmmmmmdo...",
    "...owwo.owwoodo...",
    "....oo...oo.oo....",
];
const PET_CAT_B: [&str; PET_H] = [
    "..................",
    "..oo....oo...oo...",
    "..opo..opo..olmo..",
    ".olmooooolo..omo..",
    ".ollllllllo..omo..",
    ".oleEllleElo..omo.",
    ".olllppplllo..omo.",
    "..olwwwwllo..ommo.",
    "...olmmmmooo.ommo.",
    "..ollmmmmmmmoomo..",
    "..olllmmmmmmmmo...",
    "..olllmmmmmmmdo...",
    "..oollmmmmmmmdo...",
    "...owwo.owwoodo...",
    "....oo...oo.oo....",
];

/// Draws the animated `18x15` companion pet at top-left `(x, y)` facing left toward the fire.
///
/// Cycles seamlessly on period `12` (2 idle cycles per `24`-frame loop) with a phase offset
/// from the hero so hero and pet feel independently alive.
pub fn draw_pet(
    canvas: &mut Canvas,
    x: i32,
    y: i32,
    pet: PetKind,
    palette: &PetPalette,
    frame: usize,
) {
    let phase = (frame + 3) % 12;
    let alt_pose = phase >= 6;
    let blinking = phase == 10 && matches!(pet, PetKind::Owl | PetKind::CampCat | PetKind::Fox);

    let rows: &[&str; PET_H] = match (pet, alt_pose) {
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
// WIDESCREEN CAMP SHELTERS, GUILD BANNER & RPG PROPS (280x104 PROPORTIONS)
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
    let interior_dark = palette.ground_shadow.lerp(palette.fire.char_wood, 155);
    let interior_warm = interior_dark.lerp(palette.fire.orange, 88);

    match tier {
        CampTier::Bedroll => {
            // Spacious rolled woolen bedroll + leaning travel pack (28x10)
            let left = cx - 14;
            let top = base_y - 8;
            // Travel pack leaning behind left pillow end
            canvas.fill_rect(left, top - 2, 7, 9, outline, LayerTag::Tent);
            canvas.fill_rect(left + 1, top - 1, 5, 7, palette.wood_mid, LayerTag::Tent);
            canvas.fill_rect(left + 1, top - 1, 5, 2, palette.wood_light, LayerTag::Tent);
            canvas.fill_rect(left + 3, top + 1, 1, 2, palette.fire.gold, LayerTag::Tent);
            // Groundsheet mat
            canvas.fill_rect(
                left + 5,
                base_y - 2,
                23,
                2,
                palette.canvas_dark,
                LayerTag::Tent,
            );
            // Thick quilted woolen blanket
            canvas.fill_rect(left + 6, top + 1, 21, 6, outline, LayerTag::Tent);
            canvas.fill_rect(left + 7, top + 2, 19, 4, accent, LayerTag::Tent);
            canvas.fill_rect(
                left + 7,
                top + 2,
                19,
                1,
                accent.lerp(palette.canvas_light, 90),
                LayerTag::Tent,
            );
            canvas.fill_rect(
                left + 7,
                top + 5,
                19,
                1,
                accent.lerp(outline, 95),
                LayerTag::Tent,
            );
            // Rolled canvas pillow bolster
            canvas.fill_rect(left + 6, top, 6, 7, outline, LayerTag::Tent);
            canvas.fill_rect(left + 7, top + 1, 4, 5, palette.canvas_mid, LayerTag::Tent);
            canvas.fill_rect(
                left + 8,
                top + 1,
                2,
                3,
                palette.canvas_light,
                LayerTag::Tent,
            );
            // Leather bedroll straps
            canvas.fill_rect(left + 14, top + 2, 1, 4, palette.wood_dark, LayerTag::Tent);
            canvas.fill_rect(left + 21, top + 2, 1, 4, palette.wood_dark, LayerTag::Tent);
            canvas.draw_line(left, base_y, left + 27, base_y, outline, LayerTag::Tent);
        }
        CampTier::PupTent => {
            // Spacious pitched A-frame canvas tent (38x22)
            let height = 21;
            let half_w = 18;
            // Wooden ridge pole tip
            canvas.fill_rect(
                cx,
                base_y - height - 3,
                2,
                4,
                palette.wood_mid,
                LayerTag::Tent,
            );
            canvas.set(cx, base_y - height - 3, palette.wood_light, LayerTag::Tent);
            for dy in 0..=height {
                let row_y = base_y - height + dy;
                let span = (dy * half_w) / height;
                for dx in -span..=0 {
                    let shade = if dx == -span {
                        outline
                    } else if dx < -(span * 2) / 3 {
                        palette.canvas_dark
                    } else if dx == -span / 2 {
                        palette.canvas_dark.lerp(palette.canvas_mid, 110)
                    } else {
                        palette.canvas_mid
                    };
                    canvas.set(cx + dx, row_y, shade, LayerTag::Tent);
                }
                for dx in 1..=span {
                    let shade = if dx == span {
                        outline
                    } else if dx > span - 4 {
                        palette.canvas_light
                    } else {
                        palette.canvas_mid.lerp(palette.canvas_light, 85)
                    };
                    canvas.set(cx + dx, row_y, shade, LayerTag::Tent);
                }
            }
            // Decorative accent trim near base hem
            canvas.draw_line(
                cx - 15,
                base_y - 3,
                cx + 15,
                base_y - 3,
                accent,
                LayerTag::Tent,
            );
            canvas.draw_line(
                cx - 16,
                base_y - 2,
                cx + 16,
                base_y - 2,
                accent,
                LayerTag::Tent,
            );
            // Open triangular tent doorway with warm hearth-lit interior
            let door_h = 12;
            for dy in 0..door_h {
                let row_y = base_y - door_h + 1 + dy;
                let dw = 1 + (dy * 5) / door_h;
                for dx in -dw..=dw {
                    let col = if dx > 0 && dy > 4 {
                        interior_warm
                    } else {
                        interior_dark
                    };
                    canvas.set(cx + 3 + dx, row_y, col, LayerTag::Tent);
                }
            }
            // Door flap accent edges
            canvas.draw_line(
                cx + 3,
                base_y - door_h,
                cx + 9,
                base_y,
                accent,
                LayerTag::Tent,
            );
            canvas.draw_line(
                cx + 2,
                base_y - door_h,
                cx - 3,
                base_y,
                outline,
                LayerTag::Tent,
            );
            // Guy ropes & stakes
            canvas.draw_line(
                cx - half_w,
                base_y - 3,
                cx - half_w - 3,
                base_y,
                palette.wood_dark,
                LayerTag::Tent,
            );
            canvas.draw_line(
                cx + half_w,
                base_y - 3,
                cx + half_w + 3,
                base_y,
                palette.wood_dark,
                LayerTag::Tent,
            );
            canvas.fill_rect(
                cx - half_w - 3,
                base_y - 1,
                1,
                2,
                palette.wood_mid,
                LayerTag::Tent,
            );
            canvas.fill_rect(
                cx + half_w + 3,
                base_y - 1,
                1,
                2,
                palette.wood_mid,
                LayerTag::Tent,
            );
        }
        CampTier::AdventurerTent => {
            // Reinforced 3/4 ridge-beam RPG tent (44x25, spans cx-22..=cx+22)
            let height = 24;
            let top_y = base_y - height;
            for dy in 0..=height {
                let row_y = top_y + dy;
                let left_x = cx - 11 - (dy * 10) / height;
                let right_x = cx + 8 + (dy * 13) / height;
                let ridge_x = cx + 6;
                for px in left_x..=right_x {
                    let color = if px == left_x || px == right_x || dy == 0 {
                        outline
                    } else if px < ridge_x - 5 {
                        palette.canvas_dark
                    } else if px < ridge_x {
                        palette.canvas_mid
                    } else if px > right_x - 4 {
                        palette.canvas_light
                    } else {
                        palette.canvas_mid.lerp(palette.canvas_light, 115)
                    };
                    canvas.set(px, row_y, color, LayerTag::Tent);
                }
            }
            // Sturdy timber ridge pole & front gable post
            canvas.fill_rect(cx - 11, top_y + 1, 20, 2, palette.wood_mid, LayerTag::Tent);
            canvas.draw_line(
                cx - 11,
                top_y + 1,
                cx + 8,
                top_y + 1,
                palette.wood_light,
                LayerTag::Tent,
            );
            canvas.fill_rect(cx + 7, top_y - 2, 2, 3, palette.wood_mid, LayerTag::Tent);
            // Decorative language-accent trim band
            canvas.draw_line(
                cx - 19,
                base_y - 4,
                cx + 19,
                base_y - 4,
                accent,
                LayerTag::Tent,
            );
            canvas.draw_line(
                cx - 19,
                base_y - 3,
                cx + 19,
                base_y - 3,
                accent,
                LayerTag::Tent,
            );
            // Welcoming open doorway with warm interior accent
            let door_h = 14;
            for dy in 0..door_h {
                let row_y = base_y - door_h + 1 + dy;
                let dw = 2 + (dy * 5) / door_h;
                for dx in -dw..=dw {
                    let col = if dy > 7 && dx > -1 {
                        interior_warm
                    } else {
                        interior_dark
                    };
                    canvas.set(cx + 7 + dx, row_y, col, LayerTag::Tent);
                }
            }
            // Rolled back doorway flaps + wooden front ridge beam
            canvas.draw_line(
                cx + 7,
                base_y - door_h,
                cx + 14,
                base_y,
                accent,
                LayerTag::Tent,
            );
            canvas.draw_line(cx + 6, base_y - door_h, cx, base_y, outline, LayerTag::Tent);
            // Guy lines & wooden stakes
            canvas.draw_line(
                cx - 20,
                base_y - 3,
                cx - 22,
                base_y,
                palette.wood_dark,
                LayerTag::Tent,
            );
            canvas.draw_line(
                cx + 20,
                base_y - 3,
                cx + 22,
                base_y,
                palette.wood_dark,
                LayerTag::Tent,
            );
            canvas.fill_rect(
                cx - 22,
                base_y - 1,
                1,
                2,
                palette.wood_light,
                LayerTag::Tent,
            );
            canvas.fill_rect(
                cx + 22,
                base_y - 1,
                1,
                2,
                palette.wood_light,
                LayerTag::Tent,
            );
        }
        CampTier::GuildPavilion => {
            // Grand peaked royal guild pavilion (44x30, spans cx-22..=cx+22)
            let roof_h = 14;
            let wall_h = 15;
            let wall_top = base_y - wall_h;
            let apex_y = wall_top - roof_h;

            // Finial spear pole & glowing gold/silver finial orb
            canvas.fill_rect(cx, apex_y - 5, 2, 5, palette.wood_mid, LayerTag::Tent);
            let finial_col = if gold_crest {
                palette.fire.yellow
            } else {
                palette.stone_lit
            };
            canvas.fill_rect(cx - 1, apex_y - 5, 4, 2, finial_col, LayerTag::Tent);
            canvas.set(cx, apex_y - 6, palette.fire.core, LayerTag::Tent);
            canvas.set(cx + 1, apex_y - 6, palette.fire.core, LayerTag::Tent);

            // Sweeping striped peaked pavilion canopy (half-width 21)
            for dy in 0..=roof_h {
                let row_y = apex_y + dy;
                let span = 2 + (dy * 19) / roof_h;
                for dx in -span..=span {
                    let stripe = ((dx + span) / 4) % 2 == 1;
                    let color = if dx == -span || dx == span {
                        outline
                    } else if stripe {
                        if dx < -4 {
                            accent.lerp(outline, 90)
                        } else {
                            accent
                        }
                    } else if dx < -5 {
                        palette.canvas_dark
                    } else if dx < 5 {
                        palette.canvas_mid
                    } else {
                        palette.canvas_light
                    };
                    canvas.set(cx + dx, row_y, color, LayerTag::Tent);
                }
            }

            // Pavilion vertical draped walls (half-width 19)
            for dy in 0..=wall_h {
                let row_y = wall_top + dy;
                for dx in -19..=19 {
                    let color = if dx == -19 || dx == 19 {
                        outline
                    } else if dx < -6 {
                        palette.canvas_dark
                    } else if dx < 5 {
                        palette.canvas_mid
                    } else {
                        palette.canvas_light
                    };
                    canvas.set(cx + dx, row_y, color, LayerTag::Tent);
                }
            }

            // Scalloped valance trim with gold tassels
            for dx in -20..=20 {
                let drop = i32::from((dx + 20) % 4 < 2);
                canvas.set(cx + dx, wall_top, outline, LayerTag::Tent);
                canvas.set(cx + dx, wall_top + 1, accent, LayerTag::Tent);
                canvas.set(cx + dx, wall_top + 2 + drop, accent, LayerTag::Tent);
                if gold_crest && (dx + 20) % 4 == 1 {
                    canvas.set(cx + dx, wall_top + 2, palette.fire.gold, LayerTag::Tent);
                }
            }

            // Grand draped entrance facing right toward campfire with warm interior glow
            canvas.fill_rect(cx + 2, base_y - 12, 11, 13, interior_dark, LayerTag::Tent);
            canvas.fill_rect(cx + 5, base_y - 9, 7, 10, interior_warm, LayerTag::Tent);
            canvas.fill_rect(cx + 2, base_y - 12, 1, 13, accent, LayerTag::Tent);
            canvas.fill_rect(cx + 12, base_y - 12, 1, 13, accent, LayerTag::Tent);
            // Wooden corner poles & base line
            canvas.fill_rect(
                cx - 19,
                wall_top + 2,
                1,
                wall_h - 1,
                palette.wood_dark,
                LayerTag::Tent,
            );
            canvas.fill_rect(
                cx + 19,
                wall_top + 2,
                1,
                wall_h - 1,
                palette.wood_mid,
                LayerTag::Tent,
            );
            canvas.draw_line(cx - 21, base_y, cx + 21, base_y, outline, LayerTag::Tent);

            // Golden heraldic crest medallion on canopy peak
            if gold_crest {
                canvas.fill_rect(cx - 2, apex_y + 6, 5, 4, palette.fire.gold, LayerTag::Tent);
                canvas.fill_rect(
                    cx - 1,
                    apex_y + 7,
                    3,
                    2,
                    palette.fire.yellow,
                    LayerTag::Tent,
                );
                canvas.set(cx, apex_y + 7, palette.fire.core, LayerTag::Tent);
            }
        }
    }
}

/// Draws the animated fluttering guild banner pole (`base_y` bottom) with `primary` and `trim` colors.
///
/// Pole rises `30px` tall (`base_y - 30..=base_y`) with an `11x9` heraldic swallowtail pennant
/// rippling smoothly on period `8` frames (3 exact wave cycles per `24`-frame loop).
pub fn draw_banner(
    canvas: &mut Canvas,
    pole_x: i32,
    base_y: i32,
    primary: Rgba8,
    trim: Rgba8,
    gold_finial: bool,
    frame: usize,
) {
    let top_y = base_y - 30;
    let pole_dark = Rgba8::rgb(44, 30, 26);
    let pole_light = Rgba8::rgb(122, 88, 60);

    // Tall sturdy wooden/iron flagpole + base mount
    canvas.fill_rect(pole_x, top_y, 1, 31, pole_dark, LayerTag::Prop);
    canvas.fill_rect(pole_x + 1, top_y + 1, 1, 30, pole_light, LayerTag::Prop);
    canvas.fill_rect(pole_x - 1, base_y - 1, 4, 2, pole_dark, LayerTag::Prop);

    // Gleaming spearhead finial
    let finial = if gold_finial {
        Rgba8::rgb(255, 224, 96)
    } else {
        Rgba8::rgb(184, 196, 212)
    };
    canvas.fill_rect(pole_x, top_y - 3, 2, 3, finial, LayerTag::Prop);
    canvas.set(pole_x, top_y - 4, Rgba8::rgb(255, 252, 224), LayerTag::Prop);

    // Animated 11x9 heraldic swallowtail pennant flying right (x = pole_x + 2..=pole_x + 12)
    let phase = frame % 8;
    let primary_dark = primary.lerp(pole_dark, 92);
    let primary_light = primary.lerp(Rgba8::rgb(255, 248, 224), 72);

    for col in 0..11_i32 {
        let wave_idx = (col as usize + phase) % 8;
        let dy_wave: i32 = match wave_idx {
            0..=2 => 0,
            3..=5 => 1,
            _ => -1,
        };
        let top_row = i32::from(col >= 8);
        let bot_row = if col >= 8 { 7 } else { 8 };
        for row in top_row..=bot_row {
            // Crisp V-shaped swallowtail notch at trailing edge
            if col == 10 && (3..=5).contains(&row) {
                continue;
            }
            if col == 9 && row == 4 {
                continue;
            }
            let py = top_y + 2 + row + if col >= 2 { dy_wave } else { 0 };
            let px = pole_x + 2 + col;
            let on_border = row == top_row || row == bot_row;
            let on_emblem = (col - 4).abs() + (row - 4).abs() <= 1;
            let color = if on_border || on_emblem {
                trim
            } else if wave_idx == 3 || wave_idx == 4 {
                primary_dark
            } else if wave_idx == 6 || wave_idx == 7 {
                primary_light
            } else {
                primary
            };
            canvas.set(px, py, color, LayerTag::Prop);
        }
    }
}

/// Draws the wooden/iron-banded `20x14` treasure chest (closed or open with overflowing gold).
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
    let top = base_y - 13;

    // Chunky oak chest body (20x9)
    canvas.fill_rect(x, top + 5, 20, 9, outline, LayerTag::Prop);
    canvas.fill_rect(x + 1, top + 6, 18, 7, palette.wood_mid, LayerTag::Prop);
    canvas.fill_rect(x + 1, top + 10, 18, 3, palette.wood_dark, LayerTag::Prop);
    canvas.draw_line(
        x + 1,
        top + 8,
        x + 18,
        top + 8,
        palette.wood_dark,
        LayerTag::Prop,
    );
    // Vertical iron reinforcement bands + corner rivets
    canvas.fill_rect(x + 3, top + 6, 2, 7, palette.stone_mid, LayerTag::Prop);
    canvas.fill_rect(x + 15, top + 6, 2, 7, palette.stone_mid, LayerTag::Prop);
    canvas.set(x + 3, top + 7, palette.stone_lit, LayerTag::Prop);
    canvas.set(x + 15, top + 7, palette.stone_lit, LayerTag::Prop);
    // Ornate golden lock clasp
    canvas.fill_rect(x + 8, top + 5, 4, 5, outline, LayerTag::Prop);
    canvas.fill_rect(x + 9, top + 6, 2, 3, palette.fire.gold, LayerTag::Prop);
    canvas.set(x + 9, top + 6, palette.fire.yellow, LayerTag::Prop);

    if open {
        // Raised hinged lid angled back
        canvas.fill_rect(x + 1, top - 1, 18, 5, outline, LayerTag::Prop);
        canvas.fill_rect(x + 2, top, 16, 3, palette.wood_dark, LayerTag::Prop);
        canvas.fill_rect(x + 2, top, 16, 1, palette.wood_mid, LayerTag::Prop);
        canvas.fill_rect(x + 3, top, 2, 3, palette.stone_mid, LayerTag::Prop);
        canvas.fill_rect(x + 15, top, 2, 3, palette.stone_mid, LayerTag::Prop);
        // Gleaming pile of gold coins, crown peak & cyan jewel
        canvas.fill_rect(x + 2, top + 4, 16, 2, palette.fire.gold, LayerTag::Prop);
        canvas.fill_rect(x + 4, top + 2, 12, 3, palette.fire.yellow, LayerTag::Prop);
        canvas.fill_rect(x + 7, top + 1, 6, 2, palette.fire.gold, LayerTag::Prop);
        canvas.set(x + 7, top + 1, palette.fire.core, LayerTag::Prop);
        canvas.set(x + 10, top + 1, palette.fire.core, LayerTag::Prop);
        canvas.set(x + 12, top + 1, palette.fire.core, LayerTag::Prop);
        canvas.set(x + 6, top + 3, palette.rune_glow, LayerTag::Prop);
        canvas.set(x + 13, top + 3, palette.fire.crimson, LayerTag::Prop);
    } else {
        // Domed closed oak lid with iron bands
        canvas.fill_rect(x + 1, top + 1, 18, 5, outline, LayerTag::Prop);
        canvas.fill_rect(x + 2, top + 2, 16, 3, palette.wood_light, LayerTag::Prop);
        canvas.fill_rect(x + 2, top + 4, 16, 1, palette.wood_mid, LayerTag::Prop);
        canvas.fill_rect(x + 3, top + 2, 2, 3, palette.stone_lit, LayerTag::Prop);
        canvas.fill_rect(x + 15, top + 2, 2, 3, palette.stone_lit, LayerTag::Prop);
    }

    // Periodic star/treasure sparkle on high-star accounts (period 8, divides 24)
    let glint_phase = frame % 8;
    if star_glint && glint_phase < 3 {
        let sx = x + 10;
        let sy = if open { top } else { top + 1 };
        canvas.set(sx, sy, palette.fire.core, LayerTag::Prop);
        if glint_phase == 1 {
            canvas.set(sx - 1, sy, palette.fire.yellow, LayerTag::Prop);
            canvas.set(sx + 1, sy, palette.fire.yellow, LayerTag::Prop);
            canvas.set(sx, sy - 1, palette.fire.yellow, LayerTag::Prop);
            canvas.set(sx, sy + 1, palette.fire.yellow, LayerTag::Prop);
        }
    }
}

/// Draws a sturdy `20x22` wooden A-frame weapon rack displaying unmistakable class armaments.
pub fn draw_weapon_rack(
    canvas: &mut Canvas,
    x: i32,
    base_y: i32,
    hero_class: HeroClass,
    palette: &ScenePalette,
) {
    let top = base_y - 21;
    let outline = palette.fire.char_wood;

    // Sturdy A-frame timber posts & horizontal rack crossbars
    canvas.fill_rect(x + 2, top + 4, 2, 17, palette.wood_dark, LayerTag::Prop);
    canvas.fill_rect(x + 16, top + 4, 2, 17, palette.wood_dark, LayerTag::Prop);
    canvas.fill_rect(x + 3, top + 5, 1, 15, palette.wood_mid, LayerTag::Prop);
    canvas.fill_rect(x + 16, top + 5, 1, 15, palette.wood_mid, LayerTag::Prop);
    // Horizontal crossbars
    canvas.fill_rect(x + 1, top + 8, 18, 2, palette.wood_mid, LayerTag::Prop);
    canvas.fill_rect(x + 1, top + 16, 18, 2, palette.wood_mid, LayerTag::Prop);
    canvas.draw_line(
        x + 1,
        top + 8,
        x + 18,
        top + 8,
        palette.wood_light,
        LayerTag::Prop,
    );
    // Grounded rack feet
    canvas.fill_rect(x, base_y - 1, 5, 2, outline, LayerTag::Prop);
    canvas.fill_rect(x + 15, base_y - 1, 5, 2, outline, LayerTag::Prop);

    match hero_class {
        HeroClass::ForgeKnight => {
            // Giant copper-steel warhammer + iron battle-axe
            canvas.fill_rect(x + 7, top + 4, 1, 15, palette.wood_light, LayerTag::Prop);
            canvas.fill_rect(x + 5, top + 1, 5, 4, palette.stone_mid, LayerTag::Prop);
            canvas.fill_rect(x + 6, top + 2, 3, 2, palette.fire.orange, LayerTag::Prop);
            canvas.fill_rect(x + 12, top + 3, 1, 16, palette.wood_light, LayerTag::Prop);
            canvas.fill_rect(x + 13, top + 3, 3, 4, palette.stone_lit, LayerTag::Prop);
            canvas.set(x + 15, top + 4, palette.fire.gold, LayerTag::Prop);
        }
        HeroClass::ArcaneMage => {
            // Glowing crystal-orb staff + star-tipped arcane wand
            canvas.fill_rect(x + 7, top + 4, 1, 15, palette.wood_light, LayerTag::Prop);
            canvas.fill_rect(x + 6, top + 1, 3, 3, palette.rune_glow, LayerTag::Fire);
            canvas.set(x + 7, top + 2, palette.fire.core, LayerTag::Fire);
            canvas.fill_rect(x + 12, top + 5, 1, 14, palette.wood_mid, LayerTag::Prop);
            canvas.fill_rect(x + 11, top + 3, 3, 2, palette.fire.yellow, LayerTag::Fire);
        }
        HeroClass::ShadowRanger => {
            // Tall curved recurve bow + feathered arrow quiver
            canvas.draw_line(
                x + 6,
                top + 2,
                x + 6,
                top + 17,
                palette.stone_lit,
                LayerTag::Prop,
            );
            canvas.draw_line(
                x + 6,
                top + 2,
                x + 9,
                top + 9,
                palette.wood_light,
                LayerTag::Prop,
            );
            canvas.draw_line(
                x + 9,
                top + 10,
                x + 6,
                top + 17,
                palette.wood_light,
                LayerTag::Prop,
            );
            canvas.fill_rect(x + 12, top + 7, 3, 10, palette.wood_dark, LayerTag::Prop);
            canvas.fill_rect(x + 13, top + 8, 1, 8, palette.wood_light, LayerTag::Prop);
            canvas.set(x + 12, top + 5, Rgba8::rgb(244, 240, 232), LayerTag::Prop);
            canvas.set(x + 14, top + 5, palette.fire.gold, LayerTag::Prop);
            canvas.set(x + 13, top + 6, palette.foliage[3], LayerTag::Prop);
        }
        HeroClass::SkyArtificer => {
            // Oversized brass spanner wrench + glowing aether coil rod
            canvas.fill_rect(x + 7, top + 5, 2, 14, palette.fire.gold, LayerTag::Prop);
            canvas.fill_rect(x + 5, top + 1, 2, 4, palette.fire.gold, LayerTag::Prop);
            canvas.fill_rect(x + 9, top + 1, 2, 4, palette.fire.gold, LayerTag::Prop);
            canvas.fill_rect(x + 6, top + 4, 4, 2, palette.fire.yellow, LayerTag::Prop);
            canvas.fill_rect(x + 13, top + 5, 1, 14, palette.stone_lit, LayerTag::Prop);
            canvas.fill_rect(x + 12, top + 3, 3, 3, palette.rune_glow, LayerTag::Fire);
        }
        HeroClass::IronPaladin => {
            // Silver greatsword + crimson-crested heater shield
            canvas.fill_rect(x + 7, top + 1, 2, 14, palette.stone_lit, LayerTag::Prop);
            canvas.fill_rect(x + 5, top + 14, 6, 1, palette.fire.gold, LayerTag::Prop);
            canvas.fill_rect(x + 7, top + 15, 2, 4, palette.wood_dark, LayerTag::Prop);
            canvas.fill_rect(x + 11, top + 7, 5, 8, palette.stone_lit, LayerTag::Prop);
            canvas.fill_rect(x + 12, top + 8, 3, 6, palette.fire.crimson, LayerTag::Prop);
            canvas.fill_rect(x + 13, top + 9, 1, 4, palette.fire.gold, LayerTag::Prop);
        }
        HeroClass::GuildCleric => {
            // Radiant golden sun-mace + sanctuary banner staff
            canvas.fill_rect(x + 7, top + 5, 1, 14, palette.stone_lit, LayerTag::Prop);
            canvas.fill_rect(x + 5, top + 2, 5, 3, palette.fire.gold, LayerTag::Prop);
            canvas.set(x + 7, top + 1, palette.fire.yellow, LayerTag::Fire);
            canvas.set(x + 7, top + 3, palette.fire.core, LayerTag::Fire);
            canvas.fill_rect(x + 13, top + 3, 1, 16, palette.fire.gold, LayerTag::Prop);
            canvas.fill_rect(x + 12, top + 5, 3, 4, palette.aurora_b, LayerTag::Prop);
        }
        HeroClass::WanderingBard => {
            // Spare wooden lute + slender fencing rapier
            canvas.fill_rect(x + 7, top + 3, 1, 9, palette.wood_dark, LayerTag::Prop);
            canvas.fill_ellipse(x + 7, top + 14, 3, 3, palette.wood_light, LayerTag::Prop);
            canvas.set(x + 7, top + 14, outline, LayerTag::Prop);
            canvas.fill_rect(x + 13, top + 2, 1, 14, palette.stone_lit, LayerTag::Prop);
            canvas.fill_rect(x + 12, top + 14, 3, 2, palette.fire.gold, LayerTag::Prop);
        }
    }
}

/// Draws the tall (`26px`) wrought-iron veteran lantern post with gently swaying lantern glow.
pub fn draw_lantern_post(
    canvas: &mut Canvas,
    x: i32,
    base_y: i32,
    ornate: bool,
    palette: &ScenePalette,
    frame: usize,
) {
    let top = base_y - 26;
    let iron_dark = palette.stone_dark;
    let iron_mid = palette.stone_mid;

    // Tall vertical wrought-iron post + stepped pedestal base
    canvas.fill_rect(x, top + 2, 2, 25, iron_dark, LayerTag::Prop);
    canvas.fill_rect(x + 1, top + 2, 1, 24, iron_mid, LayerTag::Prop);
    canvas.fill_rect(x - 1, base_y - 2, 4, 2, iron_mid, LayerTag::Prop);
    canvas.fill_rect(x - 2, base_y - 1, 6, 2, iron_dark, LayerTag::Prop);

    // Ornate curved hanging arm reaching right toward the clearing
    canvas.fill_rect(x, top + 1, 6, 1, iron_dark, LayerTag::Prop);
    canvas.fill_rect(x + 1, top, 4, 1, iron_mid, LayerTag::Prop);
    canvas.set(x + 5, top + 2, iron_dark, LayerTag::Prop);
    if ornate {
        canvas.set(x + 2, top + 3, iron_mid, LayerTag::Prop);
        canvas.set(x + 3, top + 2, iron_mid, LayerTag::Prop);
        canvas.set(x + 2, top + 4, iron_dark, LayerTag::Prop);
        canvas.fill_rect(x, top - 2, 2, 2, palette.fire.gold, LayerTag::Prop);
        canvas.set(x, top - 3, palette.fire.core, LayerTag::Prop);
    }

    // Gently swaying lantern housing (period 12, divides 24)
    let phase = frame % 12;
    let sway: i32 = match phase {
        2..=5 => 1,
        8..=11 => -1,
        _ => 0,
    };
    let lx = x + 3 + sway;
    let ly = top + 3;

    // Lantern roof, cage bars & bottom plate
    canvas.fill_rect(lx + 1, ly - 1, 2, 1, iron_mid, LayerTag::Prop);
    canvas.fill_rect(lx, ly, 4, 1, iron_dark, LayerTag::Prop);
    canvas.fill_rect(lx, ly + 5, 4, 1, iron_dark, LayerTag::Prop);
    for dy in 1..=4 {
        canvas.set(lx, ly + dy, iron_dark, LayerTag::Prop);
        canvas.set(lx + 3, ly + dy, iron_dark, LayerTag::Prop);
    }

    // Warm flickering lantern flame inside glass (period 6, divides 24)
    let bright = (frame % 6) < 3;
    let inner = if bright {
        palette.fire.core
    } else {
        palette.fire.yellow
    };
    canvas.fill_rect(lx + 1, ly + 1, 2, 4, palette.fire.gold, LayerTag::Fire);
    canvas.fill_rect(lx + 1, ly + 2, 2, 2, inner, LayerTag::Fire);
}

/// Draws the carved `14x30` veteran runestone monolith (with pulsing glowing runes when `glowing`).
pub fn draw_runestone(
    canvas: &mut Canvas,
    x: i32,
    base_y: i32,
    elder: bool,
    glowing: bool,
    palette: &ScenePalette,
    frame: usize,
) {
    let height = if elder { 29 } else { 24 };
    let top = base_y - height;
    let outline = palette.fire.char_wood;

    // Chiseled tapered granite monolith body (width 14: x..=x+13)
    for dy in 0..=height {
        let row_y = top + dy;
        let inset = if dy < 4 { 4 - dy } else { i32::from(dy < 7) };
        let left = x + inset;
        let right = x + 13 - inset;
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

    // Weathered stone cracks & mossy base boulders
    canvas.draw_line(
        x + 2,
        top + 8,
        x + 4,
        top + 10,
        palette.stone_dark,
        LayerTag::Prop,
    );
    canvas.draw_line(
        x + 10,
        top + 15,
        x + 12,
        top + 17,
        palette.stone_dark,
        LayerTag::Prop,
    );
    canvas.fill_rect(x + 1, base_y - 2, 5, 3, palette.foliage[1], LayerTag::Prop);
    canvas.fill_rect(x + 2, base_y - 2, 3, 1, palette.foliage[2], LayerTag::Prop);
    canvas.fill_rect(x + 9, base_y - 1, 4, 2, palette.foliage[1], LayerTag::Prop);

    // Pulsing arcane rune color (period 12, divides 24)
    let pulse_t = {
        let angle = std::f32::consts::TAU * (frame % 12) as f32 / 12.0;
        0.5 + 0.5 * angle.sin()
    };
    let rune_color = if glowing {
        let mix = (145.0 + pulse_t * 110.0) as u8;
        palette.stone_dark.lerp(palette.rune_glow, mix)
    } else {
        palette.stone_dark
    };
    let rune_core = if glowing && pulse_t > 0.55 {
        palette.rune_glow.lerp(Rgba8::rgb(245, 255, 255), 130)
    } else {
        rune_color
    };
    let rune_tag = if glowing {
        LayerTag::Fire
    } else {
        LayerTag::Prop
    };

    // Upper diamond-spear rune glyph
    let ry = top + 5;
    canvas.set(x + 6, ry, rune_color, rune_tag);
    canvas.set(x + 7, ry, rune_color, rune_tag);
    canvas.set(x + 5, ry + 1, rune_color, rune_tag);
    canvas.set(x + 8, ry + 1, rune_color, rune_tag);
    canvas.set(x + 6, ry + 2, rune_core, rune_tag);
    canvas.set(x + 7, ry + 2, rune_core, rune_tag);
    canvas.set(x + 6, ry + 3, rune_color, rune_tag);
    canvas.set(x + 6, ry + 4, rune_color, rune_tag);

    // Middle forked arcane rune glyph
    let my = ry + 7;
    canvas.set(x + 5, my, rune_color, rune_tag);
    canvas.set(x + 8, my, rune_color, rune_tag);
    canvas.set(x + 6, my + 1, rune_core, rune_tag);
    canvas.set(x + 7, my + 1, rune_core, rune_tag);
    canvas.set(x + 6, my + 2, rune_color, rune_tag);
    canvas.set(x + 7, my + 2, rune_color, rune_tag);
    canvas.set(x + 5, my + 3, rune_color, rune_tag);
    canvas.set(x + 8, my + 3, rune_color, rune_tag);

    // Elder bonus third hearth-star rune glyph
    if elder {
        let ly = my + 7;
        canvas.set(x + 6, ly, rune_color, rune_tag);
        canvas.set(x + 7, ly, rune_color, rune_tag);
        canvas.set(x + 5, ly + 1, rune_color, rune_tag);
        canvas.set(x + 6, ly + 1, rune_core, rune_tag);
        canvas.set(x + 7, ly + 1, rune_core, rune_tag);
        canvas.set(x + 8, ly + 1, rune_color, rune_tag);
        canvas.set(x + 6, ly + 2, rune_color, rune_tag);
        canvas.set(x + 7, ly + 2, rune_color, rune_tag);
    }
}

/// Draws the wider weathered `28x8` mossy log with cute red-cap mushrooms & moss patches.
pub fn draw_mossy_log(canvas: &mut Canvas, x: i32, base_y: i32, palette: &ScenePalette) {
    let outline = palette.fire.char_wood;
    let top = base_y - 7;

    // Horizontal fallen oak timber body (28x8: x..=x+27, top..=base_y)
    canvas.fill_rect(x + 1, top + 1, 26, 7, outline, LayerTag::Prop);
    canvas.fill_rect(x + 2, top + 2, 24, 5, palette.wood_mid, LayerTag::Prop);
    canvas.fill_rect(x + 2, top + 2, 24, 1, palette.wood_light, LayerTag::Prop);
    canvas.fill_rect(x + 2, top + 5, 24, 2, palette.wood_dark, LayerTag::Prop);
    // Cut end-grain spiral on right side
    canvas.fill_rect(x + 23, top + 2, 3, 5, palette.wood_light, LayerTag::Prop);
    canvas.fill_rect(x + 24, top + 3, 1, 3, palette.wood_mid, LayerTag::Prop);
    canvas.set(x + 24, top + 4, palette.wood_dark, LayerTag::Prop);
    // Bark texture cracks
    canvas.draw_line(
        x + 5,
        top + 3,
        x + 10,
        top + 3,
        palette.wood_dark,
        LayerTag::Prop,
    );
    canvas.draw_line(
        x + 14,
        top + 4,
        x + 20,
        top + 4,
        palette.wood_dark,
        LayerTag::Prop,
    );
    canvas.draw_line(
        x + 8,
        top + 5,
        x + 12,
        top + 5,
        palette.wood_dark,
        LayerTag::Prop,
    );

    // Lush creeping moss blanket along top & crevices
    canvas.fill_rect(x + 4, top + 1, 8, 2, palette.foliage[1], LayerTag::Prop);
    canvas.fill_rect(x + 5, top + 1, 6, 1, palette.foliage[2], LayerTag::Prop);
    canvas.fill_rect(x + 15, top + 1, 6, 2, palette.foliage[1], LayerTag::Prop);
    canvas.fill_rect(x + 16, top + 1, 4, 1, palette.foliage[2], LayerTag::Prop);

    // Cute storybook red-cap spotted mushrooms sprouting on & beside the log
    let cap_red = Rgba8::rgb(214, 64, 54);
    let cap_spot = Rgba8::rgb(252, 244, 228);
    let stem_cream = Rgba8::rgb(228, 212, 184);

    // Left cluster mushroom on top of log
    canvas.fill_rect(x + 6, top - 1, 4, 2, cap_red, LayerTag::Prop);
    canvas.set(x + 7, top - 1, cap_spot, LayerTag::Prop);
    canvas.set(x + 9, top, cap_spot, LayerTag::Prop);
    canvas.fill_rect(x + 7, top + 1, 2, 1, stem_cream, LayerTag::Prop);

    // Right mushroom on top of log
    canvas.fill_rect(x + 17, top - 1, 3, 2, cap_red, LayerTag::Prop);
    canvas.set(x + 18, top - 1, cap_spot, LayerTag::Prop);
    canvas.set(x + 18, top + 1, stem_cream, LayerTag::Prop);

    // Tiny companion toadstool tucked at base
    canvas.fill_rect(x + 12, top + 5, 3, 1, cap_red, LayerTag::Prop);
    canvas.set(x + 13, top + 5, cap_spot, LayerTag::Prop);
    canvas.set(x + 13, top + 6, stem_cream, LayerTag::Prop);
}

/// Draws the tall iron cooking tripod & steaming cauldron suspended cleanly above the fire core.
pub fn draw_cooking_tripod(
    canvas: &mut Canvas,
    cx: i32,
    base_y: i32,
    palette: &ScenePalette,
    frame: usize,
) {
    let apex_y = base_y - 29;
    let iron_dark = palette.stone_dark;
    let iron_mid = palette.stone_mid;
    let iron_lit = palette.stone_lit;

    // Subtle back tripod leg (behind flames)
    canvas.draw_line(cx + 5, base_y - 4, cx, apex_y, iron_dark, LayerTag::Prop);

    // Wide sturdy iron tripod legs spanning cx - 17 ..= cx + 17
    canvas.draw_line(cx - 17, base_y + 1, cx, apex_y, iron_dark, LayerTag::Prop);
    canvas.draw_line(cx + 17, base_y + 1, cx, apex_y, iron_dark, LayerTag::Prop);
    canvas.draw_line(
        cx - 16,
        base_y + 1,
        cx - 1,
        apex_y + 1,
        iron_mid,
        LayerTag::Prop,
    );
    canvas.draw_line(
        cx + 16,
        base_y + 1,
        cx + 1,
        apex_y + 1,
        iron_mid,
        LayerTag::Prop,
    );

    // Iron apex lashing ring
    canvas.fill_rect(cx - 2, apex_y - 1, 5, 2, iron_dark, LayerTag::Prop);
    canvas.fill_rect(cx - 1, apex_y - 1, 3, 1, iron_lit, LayerTag::Prop);

    // Short suspension chain keeping cauldron suspended cleanly at y = apex_y + 6 ..= apex_y + 12
    for dy in 1..=5 {
        let link = if dy % 2 == 0 { iron_mid } else { iron_dark };
        canvas.set(cx, apex_y + dy, link, LayerTag::Prop);
    }

    // Cast-iron RPG cauldron hanging cleanly ABOVE the main glowing fire core
    let pot_y = apex_y + 6;
    // Curved iron handle bail
    canvas.draw_line(cx - 4, pot_y, cx, pot_y - 2, iron_mid, LayerTag::Prop);
    canvas.draw_line(cx + 4, pot_y, cx, pot_y - 2, iron_mid, LayerTag::Prop);
    // Flared kettle rim, rounded iron belly & ember-warmed underside
    canvas.fill_rect(cx - 5, pot_y, 11, 1, iron_lit, LayerTag::Prop);
    canvas.fill_rect(cx - 4, pot_y + 1, 9, 4, iron_dark, LayerTag::Prop);
    canvas.fill_rect(
        cx - 3,
        pot_y + 5,
        7,
        1,
        palette.fire.coal_glow,
        LayerTag::Prop,
    );
    canvas.fill_rect(cx - 2, pot_y + 6, 5, 1, palette.fire.orange, LayerTag::Prop);
    // Specular metallic highlight on left side
    canvas.fill_rect(cx - 3, pot_y + 1, 1, 3, iron_mid, LayerTag::Prop);

    // Gentle rising soup steam wisps (period 8, divides 24)
    let steam_phase = frame % 8;
    let s1_y = pot_y - 2 - (steam_phase as i32 / 2);
    let s2_y = pot_y - 2 - (((steam_phase + 4) % 8) as i32 / 2);
    canvas.blend(
        cx - 3 + i32::from(steam_phase >= 4),
        s1_y,
        palette.smoke_tint,
        140,
    );
    canvas.blend(
        cx + 3 - i32::from(steam_phase < 4),
        s2_y,
        palette.smoke_tint,
        125,
    );
    canvas.blend(
        cx + if (steam_phase % 4) < 2 { -1 } else { 1 },
        s1_y - 2,
        palette.smoke_tint,
        85,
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
    use crate::model::{Biome, CampTier, FRAME_COUNT, HeroClass, PetKind, Season, Theme};
    use crate::palette::{Rgba8, class_palette, pet_palette, scene_palette};
    use crate::sprites::{
        HERO_H, HERO_W, PET_CAT_A, PET_CAT_B, PET_FALCON_A, PET_FALCON_B, PET_FERRIS_A,
        PET_FERRIS_B, PET_FOX_A, PET_FOX_B, PET_GOPHER_A, PET_GOPHER_B, PET_H, PET_OWL_A,
        PET_OWL_B, PET_W, PET_WOLF_A, PET_WOLF_B, draw_banner, draw_cooking_tripod, draw_hero,
        draw_lantern_post, draw_mossy_log, draw_pet, draw_pixel_text, draw_runestone, draw_shelter,
        draw_treasure_chest, draw_weapon_rack, hero_grid,
    };

    #[test]
    fn all_hero_grids_are_exact_24x30() {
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
            assert_eq!(grid.len(), HERO_H);
            for (idx, row) in grid.iter().enumerate() {
                assert_eq!(
                    row.len(),
                    HERO_W,
                    "class {class:?} row {idx} width mismatch"
                );
            }
        }
    }

    #[test]
    fn all_pet_grids_are_exact_18x15() {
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
        for (grid_idx, grid) in grids.iter().enumerate() {
            assert_eq!(grid.len(), PET_H);
            for (row_idx, row) in grid.iter().enumerate() {
                assert_eq!(
                    row.len(),
                    PET_W,
                    "pet grid {grid_idx} row {row_idx} width mismatch"
                );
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
            let mut canvas = Canvas::new(48, 48);
            let pal = class_palette(class, Theme::Dark);
            draw_hero(&mut canvas, 10, 10, class, &pal, accent, 0, false);
            let hero_px = canvas
                .tags()
                .iter()
                .filter(|&&tag| tag == LayerTag::Hero)
                .count();
            assert!(
                hero_px >= 180,
                "class {class:?} drew too few pixels: {hero_px}"
            );

            let mut rest_canvas = Canvas::new(48, 48);
            draw_hero(&mut rest_canvas, 10, 10, class, &pal, accent, 19, true);
            assert!(rest_canvas.tags().contains(&LayerTag::Hero));

            let pet = class.default_pet();
            let mut pet_canvas = Canvas::new(36, 36);
            let pet_pal = pet_palette(pet, 0, Theme::Dark);
            draw_pet(&mut pet_canvas, 8, 8, pet, &pet_pal, 0);
            let pet_px = pet_canvas
                .tags()
                .iter()
                .filter(|&&tag| tag == LayerTag::Pet)
                .count();
            assert!(pet_px >= 80, "pet {pet:?} drew too few pixels: {pet_px}");
        }
    }

    #[test]
    fn hero_and_pet_animations_loop_seamlessly_at_frame_count() {
        let pal = class_palette(HeroClass::ArcaneMage, Theme::Dark);
        let accent = Rgba8::rgb(120, 200, 255);
        let mut h0 = Canvas::new(40, 44);
        let mut h_wrap = Canvas::new(40, 44);
        draw_hero(&mut h0, 8, 6, HeroClass::ArcaneMage, &pal, accent, 0, false);
        draw_hero(
            &mut h_wrap,
            8,
            6,
            HeroClass::ArcaneMage,
            &pal,
            accent,
            FRAME_COUNT,
            false,
        );
        assert_eq!(h0, h_wrap);

        let pet_pal = pet_palette(PetKind::Fox, 0, Theme::Dark);
        let mut p0 = Canvas::new(32, 32);
        let mut p_wrap = Canvas::new(32, 32);
        draw_pet(&mut p0, 6, 6, PetKind::Fox, &pet_pal, 0);
        draw_pet(&mut p_wrap, 6, 6, PetKind::Fox, &pet_pal, FRAME_COUNT);
        assert_eq!(p0, p_wrap);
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
            let mut canvas = Canvas::new(280, 104);
            draw_shelter(&mut canvas, 50, 82, tier, &pal, accent, true);
            assert!(canvas.tags().contains(&LayerTag::Tent));
        }

        let mut canvas = Canvas::new(280, 104);
        draw_banner(&mut canvas, 80, 82, accent, pal.fire.gold, true, 3);
        draw_treasure_chest(&mut canvas, 192, 84, true, true, &pal, 1);
        draw_weapon_rack(&mut canvas, 244, 83, HeroClass::ForgeKnight, &pal);
        draw_lantern_post(&mut canvas, 14, 82, true, &pal, 4);
        draw_runestone(&mut canvas, 220, 83, true, true, &pal, 6);
        draw_mossy_log(&mut canvas, 30, 94, &pal);
        draw_cooking_tripod(&mut canvas, 140, 83, &pal, 2);
        draw_pixel_text(
            &mut canvas,
            8,
            94,
            "LV.12 FORGE KNIGHT · 42D",
            Rgba8::rgb(247, 234, 208),
            Some(Rgba8::rgb(18, 14, 24)),
            LayerTag::Prop,
        );
        assert!(canvas.tags().contains(&LayerTag::Prop));
    }
}
