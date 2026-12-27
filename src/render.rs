use crate::config::*;
use crate::physics::World;
use macroquad::prelude::*;

// 8x8 cute robot/runner sprite ('.' = transparent, '1' = body, '2' = visor/eye, '3' = trim/boots)
const SPRITE: [&str; 8] = [
    "..1111..", ".111111.", ".122221.", ".111111.", "..1111..", ".111111.", "..1..1..", ".33..33.",
];

fn draw_pixel_player(pos: Vec2, shake: Vec2, facing: f32, body: Color, visor: Color, trim: Color) {
    let pixel_w = PLAYER_SIZE.x / 8.0;
    let pixel_h = PLAYER_SIZE.y / 8.0;

    for (row, line) in SPRITE.iter().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            let color = match ch {
                '1' => body,
                '2' => visor,
                '3' => trim,
                _ => continue,
            };
            // Flip horizontally when facing left
            let draw_col = if facing < 0.0 { 7 - col } else { col };
            draw_rectangle(
                pos.x + shake.x + draw_col as f32 * pixel_w,
                pos.y + shake.y + row as f32 * pixel_h,
                pixel_w + 0.5, // slight overlap prevents thin seam lines
                pixel_h + 0.5,
                color,
            );
        }
    }
}

pub fn draw_world(world: &World) {
    let shake = if world.shake_timer > 0.0 {
        vec2(
            rand::gen_range(-SHAKE_STRENGTH, SHAKE_STRENGTH),
            rand::gen_range(-SHAKE_STRENGTH, SHAKE_STRENGTH),
        )
    } else {
        Vec2::ZERO
    };

    clear_background(Color::from_rgba(18, 20, 28, 255));

    // Platforms
    for plat in &world.platforms {
        draw_rectangle(
            plat.x + shake.x,
            plat.y + shake.y,
            plat.w,
            plat.h,
            Color::from_rgba(52, 58, 76, 255),
        );
    }

    // Bounce pads (mint green)
    for pad in &world.bounce_pads {
        draw_rectangle(
            pad.x + shake.x,
            pad.y + shake.y,
            pad.w,
            pad.h,
            Color::from_rgba(100, 245, 165, 255),
        );
    }

    // Dash reset orbs
    for orb in &world.orbs {
        if orb.respawn_timer <= 0.0 {
            let pulse = (get_time() as f32 * 5.0).sin() * 2.5;
            draw_circle(
                orb.pos.x + shake.x,
                orb.pos.y + shake.y,
                orb.radius + pulse,
                Color::from_rgba(255, 205, 65, 90),
            );
            draw_circle(
                orb.pos.x + shake.x,
                orb.pos.y + shake.y,
                orb.radius * 0.72,
                Color::from_rgba(255, 220, 100, 255),
            );
        }
    }

    // Dash trail ghosts
    for t in &world.trails {
        let alpha = (t.life / 0.16).clamp(0.0, 1.0) * 0.5;
        draw_rectangle(
            t.pos.x + shake.x,
            t.pos.y + shake.y,
            PLAYER_SIZE.x,
            PLAYER_SIZE.y,
            Color::from_rgba(110, 225, 255, (alpha * 255.0) as u8),
        );
    }

    // Player (color shows dash readiness: white = dashing, cyan = ready, slate = spent)
    let (body, visor, trim) = if world.dash_timer > 0.0 {
        (
            WHITE,
            Color::from_rgba(120, 235, 255, 255),
            Color::from_rgba(200, 240, 255, 255),
        )
    } else if world.can_dash {
        (
            Color::from_rgba(100, 215, 255, 255),
            Color::from_rgba(20, 28, 45, 255),
            Color::from_rgba(60, 140, 200, 255),
        )
    } else {
        (
            Color::from_rgba(130, 140, 165, 255),
            Color::from_rgba(40, 46, 62, 255),
            Color::from_rgba(85, 92, 115, 255),
        )
    };
    draw_pixel_player(world.pos, shake, world.facing, body, visor, trim);

    // Particles
    for p in &world.particles {
        let alpha = (p.life / p.max_life).clamp(0.0, 1.0);
        draw_rectangle(
            p.pos.x + shake.x,
            p.pos.y + shake.y,
            p.size,
            p.size,
            Color::new(p.color.r, p.color.g, p.color.b, alpha),
        );
    }

    // Minimal HUD
    draw_text(
        "Move: A/D or Arrows  |  Jump: Space / W / Up  |  Dash: Shift / E / X  |  R: Reset",
        18.0,
        28.0,
        18.0,
        Color::from_rgba(160, 170, 195, 220),
    );
    draw_text(
        &format!("Orbs: {}", world.score),
        ARENA_W - 110.0,
        28.0,
        20.0,
        Color::from_rgba(255, 220, 100, 240),
    );
}
