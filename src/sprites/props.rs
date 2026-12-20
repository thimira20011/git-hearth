//! Animated guild banner, veteran monuments, treasure chest, weapon rack, mossy log, and tripod.

use crate::canvas::{Canvas, LayerTag};
use crate::model::HeroClass;
use crate::palette::{Rgba8, ScenePalette};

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

/// Draws a weathered wooden trail signpost & stone cairn for `Wayfarer` (`1-2y`) accounts.
pub fn draw_wayfarer_post(canvas: &mut Canvas, x: i32, base_y: i32, palette: &ScenePalette) {
    let top = base_y - 17;
    let outline = palette.fire.char_wood;

    // Stacked trailhead cairn stones anchoring the base
    canvas.fill_rect(x - 2, base_y - 2, 7, 3, palette.stone_dark, LayerTag::Prop);
    canvas.fill_rect(x - 1, base_y - 3, 5, 2, palette.stone_mid, LayerTag::Prop);
    canvas.fill_rect(x, base_y - 3, 2, 1, palette.stone_lit, LayerTag::Prop);

    // Timber milepost stake
    canvas.fill_rect(x, top, 2, 15, palette.wood_dark, LayerTag::Prop);
    canvas.fill_rect(x + 1, top + 1, 1, 14, palette.wood_mid, LayerTag::Prop);
    canvas.set(x, top - 1, outline, LayerTag::Prop);
    canvas.set(x + 1, top - 1, outline, LayerTag::Prop);

    // Pointed wooden direction sign facing right toward the hearth
    canvas.fill_rect(x - 1, top + 2, 9, 4, outline, LayerTag::Prop);
    canvas.fill_rect(x, top + 3, 7, 2, palette.wood_mid, LayerTag::Prop);
    canvas.fill_rect(x, top + 3, 6, 1, palette.wood_light, LayerTag::Prop);
    canvas.set(x + 8, top + 3, outline, LayerTag::Prop);
    canvas.set(x + 8, top + 4, outline, LayerTag::Prop);
    canvas.set(x + 7, top + 3, palette.wood_light, LayerTag::Prop);
    // Tiny carved trail glyph
    canvas.set(x + 2, top + 4, palette.wood_dark, LayerTag::Prop);
    canvas.set(x + 4, top + 4, palette.wood_dark, LayerTag::Prop);
}

/// Draws the iron cooking tripod frame and suspension chain behind the fire core.
pub fn draw_cooking_tripod_frame(
    canvas: &mut Canvas,
    cx: i32,
    base_y: i32,
    palette: &ScenePalette,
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
}

/// Draws the cast-iron cauldron, flame licks, and rising steam wisps in front of the fire core.
pub fn draw_cooking_cauldron(
    canvas: &mut Canvas,
    cx: i32,
    base_y: i32,
    palette: &ScenePalette,
    frame: usize,
) {
    let apex_y = base_y - 29;
    let pot_y = apex_y + 6;
    let iron_dark = palette.stone_dark;
    let iron_mid = palette.stone_mid;
    let iron_lit = palette.stone_lit;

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

    // Lively foreground flame licks kissing the cauldron underside (period 6, divides 24)
    let lick_shift = if (frame % 6) < 3 { -1 } else { 1 };
    canvas.set(
        cx + lick_shift,
        pot_y + 6,
        palette.fire.gold,
        LayerTag::Fire,
    );
    canvas.set(
        cx - lick_shift * 2,
        pot_y + 5,
        palette.fire.orange,
        LayerTag::Fire,
    );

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

/// Draws the tall iron cooking tripod & steaming cauldron suspended cleanly above the fire core.
pub fn draw_cooking_tripod(
    canvas: &mut Canvas,
    cx: i32,
    base_y: i32,
    palette: &ScenePalette,
    frame: usize,
) {
    draw_cooking_tripod_frame(canvas, cx, base_y, palette);
    draw_cooking_cauldron(canvas, cx, base_y, palette, frame);
}

/// Draws a cozy pixel birthday cake with flickering candle for GitHub account anniversaries.
pub fn draw_anniversary_cake(
    canvas: &mut Canvas,
    x: i32,
    base_y: i32,
    palette: &ScenePalette,
    frame: usize,
) {
    let outline = palette.fire.char_wood;
    let cake = Rgba8::rgb(198, 126, 78);
    let icing = Rgba8::rgb(252, 242, 236);
    let berry = Rgba8::rgb(228, 74, 96);

    // Wooden platter + 2-tier frosted cake (10x7)
    canvas.fill_rect(x, base_y - 1, 10, 2, outline, LayerTag::Prop);
    canvas.fill_rect(x + 1, base_y - 5, 8, 4, outline, LayerTag::Prop);
    canvas.fill_rect(x + 2, base_y - 4, 6, 3, cake, LayerTag::Prop);
    canvas.fill_rect(x + 2, base_y - 5, 6, 2, icing, LayerTag::Prop);
    canvas.set(x + 3, base_y - 4, berry, LayerTag::Prop);
    canvas.set(x + 6, base_y - 4, berry, LayerTag::Prop);

    // Candle + gently flickering flame (period 6, divides 24)
    canvas.fill_rect(x + 4, base_y - 8, 2, 3, icing, LayerTag::Prop);
    canvas.set(x + 4, base_y - 7, berry, LayerTag::Prop);
    let flame_x = x + 4 + i32::from((frame % 6) >= 3);
    canvas.set(flame_x, base_y - 9, palette.fire.gold, LayerTag::Fire);
    canvas.set(x + 5, base_y - 9, palette.fire.orange, LayerTag::Fire);
    canvas.set(flame_x, base_y - 10, palette.fire.core, LayerTag::Fire);
}

/// Draws a smiling glowing jack-o'-lantern pumpkin for late October (`Oct 25–31`).
pub fn draw_halloween_pumpkin(
    canvas: &mut Canvas,
    x: i32,
    base_y: i32,
    palette: &ScenePalette,
    frame: usize,
) {
    let outline = palette.fire.char_wood;
    let rind_dark = Rgba8::rgb(176, 74, 24);
    let rind_mid = Rgba8::rgb(230, 114, 32);
    let rind_lit = Rgba8::rgb(248, 152, 52);
    let stem = Rgba8::rgb(64, 108, 48);

    // Stem
    canvas.fill_rect(x + 4, base_y - 8, 2, 2, stem, LayerTag::Prop);
    // Rounded pumpkin body (10x7)
    canvas.fill_rect(x + 1, base_y - 6, 8, 6, outline, LayerTag::Prop);
    canvas.fill_rect(x, base_y - 5, 10, 4, outline, LayerTag::Prop);
    canvas.fill_rect(x + 1, base_y - 5, 8, 4, rind_mid, LayerTag::Prop);
    canvas.fill_rect(x + 2, base_y - 6, 6, 1, rind_lit, LayerTag::Prop);
    canvas.fill_rect(x + 1, base_y - 2, 8, 1, rind_dark, LayerTag::Prop);

    // Flickering carved eyes & grin (period 8, divides 24)
    let glow = if (frame % 8) < 4 {
        palette.fire.yellow
    } else {
        palette.fire.gold
    };
    canvas.set(x + 3, base_y - 4, glow, LayerTag::Fire);
    canvas.set(x + 6, base_y - 4, glow, LayerTag::Fire);
    canvas.set(x + 3, base_y - 2, glow, LayerTag::Fire);
    canvas.set(x + 4, base_y - 2, palette.fire.core, LayerTag::Fire);
    canvas.set(x + 5, base_y - 2, palette.fire.core, LayerTag::Fire);
    canvas.set(x + 6, base_y - 2, glow, LayerTag::Fire);
}

/// Draws warm twinkling festive fairy lights draped along the camp shelter eave (`Dec 20–30`).
pub fn draw_festive_tent_lights(
    canvas: &mut Canvas,
    cx: i32,
    base_y: i32,
    tier: crate::model::CampTier,
    palette: &ScenePalette,
    frame: usize,
) {
    let bulbs: [(i32, i32); 7] = match tier {
        crate::model::CampTier::Bedroll => [
            (cx - 10, base_y - 7),
            (cx - 6, base_y - 6),
            (cx - 2, base_y - 7),
            (cx + 2, base_y - 6),
            (cx + 6, base_y - 7),
            (cx + 10, base_y - 6),
            (cx + 12, base_y - 7),
        ],
        crate::model::CampTier::PupTent => [
            (cx - 12, base_y - 7),
            (cx - 8, base_y - 11),
            (cx - 4, base_y - 16),
            (cx, base_y - 19),
            (cx + 4, base_y - 16),
            (cx + 8, base_y - 11),
            (cx + 12, base_y - 7),
        ],
        crate::model::CampTier::AdventurerTent => [
            (cx - 15, base_y - 11),
            (cx - 10, base_y - 17),
            (cx - 5, base_y - 22),
            (cx, base_y - 22),
            (cx + 5, base_y - 22),
            (cx + 10, base_y - 17),
            (cx + 15, base_y - 11),
        ],
        crate::model::CampTier::GuildPavilion => [
            (cx - 18, base_y - 14),
            (cx - 12, base_y - 13),
            (cx - 6, base_y - 14),
            (cx, base_y - 13),
            (cx + 6, base_y - 14),
            (cx + 12, base_y - 13),
            (cx + 18, base_y - 14),
        ],
    };

    let colors = [
        palette.fire.yellow,
        Rgba8::rgb(238, 76, 76),
        Rgba8::rgb(78, 224, 138),
        palette.fire.gold,
    ];
    let phase = (frame / 3) % 4; // period 12 divides 24
    for (idx, &(bx, by)) in bulbs.iter().enumerate() {
        let lit = (idx + phase) % 2 == 0;
        let col = colors[idx % colors.len()];
        if lit {
            canvas.set(bx, by, col, LayerTag::Fire);
        } else {
            canvas.set(
                bx,
                by,
                col.lerp(palette.fire.char_wood, 120),
                LayerTag::Tent,
            );
        }
    }
}

/// Draws a wooden PR quest noticeboard (`11x13`) with pinned parchment flyers and wax seal
/// (unlocked at `20+` trailing-year pull requests).
pub fn draw_quest_board(canvas: &mut Canvas, x: i32, base_y: i32, palette: &ScenePalette) {
    let top = base_y - 12;
    let outline = palette.fire.char_wood;
    let parchment = Rgba8::rgb(242, 231, 204);
    let ink = Rgba8::rgb(78, 60, 48);
    let wax = palette.fire.crimson;

    // Grounded oak support legs
    canvas.fill_rect(x + 1, top + 8, 2, 5, outline, LayerTag::Prop);
    canvas.fill_rect(x + 8, top + 8, 2, 5, outline, LayerTag::Prop);
    canvas.fill_rect(x + 2, top + 8, 1, 4, palette.wood_dark, LayerTag::Prop);
    canvas.fill_rect(x + 8, top + 8, 1, 4, palette.wood_dark, LayerTag::Prop);

    // Pitched shingle cap & timber frame
    canvas.fill_rect(x, top, 11, 1, outline, LayerTag::Prop);
    canvas.fill_rect(x + 1, top + 1, 9, 1, palette.wood_light, LayerTag::Prop);
    canvas.fill_rect(x, top + 2, 11, 7, outline, LayerTag::Prop);
    canvas.fill_rect(x + 1, top + 2, 9, 6, palette.wood_mid, LayerTag::Prop);
    canvas.fill_rect(x + 2, top + 3, 7, 4, palette.wood_dark, LayerTag::Prop);

    // Two pinned parchment quest sheets with ink lines and red wax seal
    canvas.fill_rect(x + 2, top + 3, 3, 4, parchment, LayerTag::Prop);
    canvas.set(x + 3, top + 3, wax, LayerTag::Prop);
    canvas.set(x + 3, top + 5, ink, LayerTag::Prop);

    canvas.fill_rect(x + 6, top + 3, 3, 3, parchment, LayerTag::Prop);
    canvas.set(x + 7, top + 3, palette.fire.gold, LayerTag::Prop);
    canvas.set(x + 7, top + 5, ink, LayerTag::Prop);
}

/// Draws a carved oak code-review scroll lectern (`9x11`) holding an open parchment and quill
/// (unlocked at `30+` trailing-year pull request reviews).
pub fn draw_scroll_lectern(canvas: &mut Canvas, x: i32, base_y: i32, palette: &ScenePalette) {
    let top = base_y - 10;
    let outline = palette.fire.char_wood;
    let parchment = Rgba8::rgb(246, 236, 212);
    let ink = Rgba8::rgb(82, 62, 50);

    // Stepped oak pedestal & stem
    canvas.fill_rect(x + 2, base_y - 1, 5, 2, outline, LayerTag::Prop);
    canvas.fill_rect(x + 3, base_y - 1, 3, 1, palette.wood_mid, LayerTag::Prop);
    canvas.fill_rect(x + 3, top + 4, 3, 5, outline, LayerTag::Prop);
    canvas.fill_rect(x + 4, top + 4, 1, 5, palette.wood_light, LayerTag::Prop);

    // Angled desk shelf
    canvas.fill_rect(x, top + 2, 9, 3, outline, LayerTag::Prop);
    canvas.fill_rect(x + 1, top + 3, 7, 1, palette.wood_mid, LayerTag::Prop);

    // Open parchment scroll with ink lines + upright feather quill
    canvas.fill_rect(x + 1, top + 1, 7, 2, parchment, LayerTag::Prop);
    canvas.set(x + 2, top + 2, ink, LayerTag::Prop);
    canvas.set(x + 4, top + 2, ink, LayerTag::Prop);
    canvas.set(x + 6, top + 1, palette.fire.gold, LayerTag::Prop);
    canvas.set(x + 7, top, Rgba8::rgb(240, 244, 250), LayerTag::Prop);
    canvas.set(x + 8, top - 1, palette.rune_glow, LayerTag::Prop);
}
