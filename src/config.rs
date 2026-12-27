use macroquad::prelude::Vec2;

// Fixed physics rate (120 Hz) for deterministic behavior across frame rates
pub const FIXED_DT: f32 = 1.0 / 120.0;

// Arena & Player
pub const ARENA_W: f32 = 960.0;
pub const ARENA_H: f32 = 540.0;
pub const PLAYER_SIZE: Vec2 = Vec2::new(28.0, 28.0);

// Horizontal Movement
pub const MOVE_SPEED: f32 = 340.0;
pub const GROUND_ACCEL: f32 = 2800.0;
pub const GROUND_FRICTION: f32 = 2400.0;
pub const AIR_ACCEL: f32 = 1800.0;
pub const AIR_DRAG: f32 = 400.0;

// Gravity & Jump (v = -700, g = 1650 -> ~148 px max jump height)
pub const GRAVITY: f32 = 1650.0;
pub const FALL_GRAVITY_MULT: f32 = 1.45;
pub const MAX_FALL_SPEED: f32 = 900.0;
pub const JUMP_FORCE: f32 = -700.0;
pub const JUMP_CUT_MULT: f32 = 0.45;
pub const COYOTE_TIME: f32 = 0.11;
pub const JUMP_BUFFER: f32 = 0.11;

// Dash
pub const DASH_SPEED: f32 = 920.0;
pub const DASH_DURATION: f32 = 0.14;
pub const DASH_COOLDOWN: f32 = 0.25;
pub const DASH_EXIT_MULT: f32 = 0.45;

// Bounce Pad (elastic impulse)
pub const BOUNCE_FORCE: f32 = -880.0;

// Game Feel ("Juice")
pub const HITSTOP_DURATION: f32 = 0.045;
pub const SHAKE_STRENGTH: f32 = 7.0;
