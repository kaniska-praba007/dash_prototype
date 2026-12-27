mod config;
mod physics;
mod render;

use config::*;
use macroquad::prelude::*;
use physics::{InputState, World};
use render::draw_world;

fn window_conf() -> Conf {
    Conf {
        window_title: "Task 01 — Dash, Jump & Bounce Prototype".to_string(),
        window_width: ARENA_W as i32,
        window_height: ARENA_H as i32,
        window_resizable: false,
        ..Default::default()
    }
}

fn read_input() -> InputState {
    let mut x = 0.0;
    if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
        x -= 1.0;
    }
    if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
        x += 1.0;
    }

    let mut y = 0.0;
    if is_key_down(KeyCode::W) || is_key_down(KeyCode::Up) {
        y -= 1.0;
    }
    if is_key_down(KeyCode::S) || is_key_down(KeyCode::Down) {
        y += 1.0;
    }

    let jump_pressed =
        is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::W) || is_key_pressed(KeyCode::Up);
    let jump_held =
        is_key_down(KeyCode::Space) || is_key_down(KeyCode::W) || is_key_down(KeyCode::Up);
    let dash_pressed = is_key_pressed(KeyCode::LeftShift)
        || is_key_pressed(KeyCode::RightShift)
        || is_key_pressed(KeyCode::E)
        || is_key_pressed(KeyCode::X);

    InputState {
        x,
        y,
        jump_pressed,
        jump_held,
        dash_pressed,
    }
}

#[macroquad::main(window_conf)]
async fn main() {
    let mut world = World::new();
    let mut accumulator = 0.0;

    // Buffer one-frame button presses so they aren't missed between fixed steps
    let mut pending_jump = false;
    let mut pending_dash = false;

    loop {
        if is_key_pressed(KeyCode::R) {
            world.reset();
            accumulator = 0.0;
            pending_jump = false;
            pending_dash = false;
        }

        let input = read_input();
        pending_jump |= input.jump_pressed;
        pending_dash |= input.dash_pressed;

        accumulator += get_frame_time().min(0.05);
        while accumulator >= FIXED_DT {
            let step_input = InputState {
                jump_pressed: pending_jump,
                dash_pressed: pending_dash,
                ..input
            };
            world.step(step_input, FIXED_DT);
            pending_jump = false;
            pending_dash = false;
            accumulator -= FIXED_DT;
        }

        draw_world(&world);
        next_frame().await;
    }
}
