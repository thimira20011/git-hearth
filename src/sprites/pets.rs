//! `18x15` animated companion pet sprites.

use crate::canvas::{Canvas, LayerTag};
use crate::model::PetKind;
use crate::palette::{PetPalette, Rgba8};

use super::{assert_grid_width, blit_grid};

/// Native pixel width of every companion pet sprite grid.
pub(super) const PET_W: usize = 18;
/// Native pixel height of every companion pet sprite grid.
pub(super) const PET_H: usize = 15;

const _: () = {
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
// 18x15 PET SPRITES (Facing LEFT toward the campfire, 2-frame idle animations)
// ============================================================================

/// Rust — Ferris Crab (Frame A: pincers wide open; Frame B: claws snapped up & legs scuttled).
pub(super) const PET_FERRIS_A: [&str; PET_H] = [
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
pub(super) const PET_FERRIS_B: [&str; PET_H] = [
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
pub(super) const PET_OWL_A: [&str; PET_H] = [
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
pub(super) const PET_OWL_B: [&str; PET_H] = [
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
pub(super) const PET_FOX_A: [&str; PET_H] = [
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
pub(super) const PET_FOX_B: [&str; PET_H] = [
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
pub(super) const PET_GOPHER_A: [&str; PET_H] = [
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
pub(super) const PET_GOPHER_B: [&str; PET_H] = [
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
pub(super) const PET_WOLF_A: [&str; PET_H] = [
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
pub(super) const PET_WOLF_B: [&str; PET_H] = [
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
pub(super) const PET_FALCON_A: [&str; PET_H] = [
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
pub(super) const PET_FALCON_B: [&str; PET_H] = [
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
pub(super) const PET_CAT_A: [&str; PET_H] = [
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
pub(super) const PET_CAT_B: [&str; PET_H] = [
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
