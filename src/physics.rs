use crate::config::*;
use macroquad::prelude::*;

#[derive(Clone, Copy, Default)]
pub struct InputState {
    pub x: f32,
    pub y: f32,
    pub jump_pressed: bool,
    pub jump_held: bool,
    pub dash_pressed: bool,
}

pub struct Particle {
    pub pos: Vec2,
    pub vel: Vec2,
    pub life: f32,
    pub max_life: f32,
    pub size: f32,
    pub color: Color,
}

pub struct TrailGhost {
    pub pos: Vec2,
    pub life: f32,
}

pub struct ResetOrb {
    pub pos: Vec2,
    pub radius: f32,
    pub respawn_timer: f32,
}

pub struct World {
    pub platforms: Vec<Rect>,
    pub bounce_pads: Vec<Rect>,
    pub orbs: Vec<ResetOrb>,

    pub pos: Vec2,
    pub vel: Vec2,
    pub grounded: bool,
    pub facing: f32,

    pub coyote_timer: f32,
    pub jump_buffer_timer: f32,
    pub can_dash: bool,
    pub dash_timer: f32,
    pub dash_cooldown_timer: f32,
    pub dash_dir: Vec2,

    pub hitstop_timer: f32,
    pub shake_timer: f32,
    pub trail_spawn_timer: f32,
    pub particles: Vec<Particle>,
    pub trails: Vec<TrailGhost>,
    pub score: u32,
}

impl World {
    pub fn new() -> Self {
        let mut world = Self {
            platforms: vec![
                Rect::new(0.0, ARENA_H - 36.0, ARENA_W, 36.0), // Floor
                Rect::new(120.0, 390.0, 180.0, 18.0),          // Left low
                Rect::new(660.0, 390.0, 180.0, 18.0),          // Right low
                Rect::new(380.0, 295.0, 200.0, 18.0),          // Center mid
                Rect::new(180.0, 195.0, 150.0, 18.0),          // Left high
                Rect::new(630.0, 195.0, 150.0, 18.0),          // Right high
            ],
            bounce_pads: vec![],
            orbs: vec![
                ResetOrb {
                    pos: vec2(480.0, 185.0),
                    radius: 13.0,
                    respawn_timer: 0.0,
                },
                ResetOrb {
                    pos: vec2(300.0, 310.0),
                    radius: 13.0,
                    respawn_timer: 0.0,
                },
                ResetOrb {
                    pos: vec2(660.0, 310.0),
                    radius: 13.0,
                    respawn_timer: 0.0,
                },
            ],
            pos: Vec2::ZERO,
            vel: Vec2::ZERO,
            grounded: false,
            facing: 1.0,
            coyote_timer: 0.0,
            jump_buffer_timer: 0.0,
            can_dash: true,
            dash_timer: 0.0,
            dash_cooldown_timer: 0.0,
            dash_dir: vec2(1.0, 0.0),
            hitstop_timer: 0.0,
            shake_timer: 0.0,
            trail_spawn_timer: 0.0,
            particles: Vec::new(),
            trails: Vec::new(),
            score: 0,
        };
        world.reset();
        world
    }

    pub fn reset(&mut self) {
        self.pos = vec2(450.0, ARENA_H - 120.0);
        self.vel = Vec2::ZERO;
        self.grounded = false;
        self.coyote_timer = 0.0;
        self.jump_buffer_timer = 0.0;
        self.can_dash = true;
        self.dash_timer = 0.0;
        self.dash_cooldown_timer = 0.0;
        self.hitstop_timer = 0.0;
        self.shake_timer = 0.0;
        self.trails.clear();
        self.particles.clear();
        self.score = 0;
        for orb in &mut self.orbs {
            orb.respawn_timer = 0.0;
        }
    }

    pub fn step(&mut self, input: InputState, dt: f32) {
        if self.hitstop_timer > 0.0 {
            self.hitstop_timer -= dt;
            self.shake_timer = (self.shake_timer - dt).max(0.0);
            return;
        }

        self.shake_timer = (self.shake_timer - dt).max(0.0);

        if input.x != 0.0 {
            self.facing = input.x;
        }

        // --- Timers ---
        if self.grounded {
            self.coyote_timer = COYOTE_TIME;
            self.can_dash = true;
        } else {
            self.coyote_timer = (self.coyote_timer - dt).max(0.0);
        }

        if input.jump_pressed {
            self.jump_buffer_timer = JUMP_BUFFER;
        } else {
            self.jump_buffer_timer = (self.jump_buffer_timer - dt).max(0.0);
        }

        self.dash_cooldown_timer = (self.dash_cooldown_timer - dt).max(0.0);

        // --- Dash Start ---
        if input.dash_pressed && self.can_dash && self.dash_cooldown_timer <= 0.0 {
            let raw_dir = vec2(input.x, input.y);
            self.dash_dir = if raw_dir.length_squared() > 0.0 {
                raw_dir.normalize()
            } else {
                vec2(self.facing, 0.0)
            };
            self.dash_timer = DASH_DURATION;
            self.dash_cooldown_timer = DASH_COOLDOWN;
            self.can_dash = false;
            self.vel = self.dash_dir * DASH_SPEED;
            self.shake_timer = 0.09;
            spawn_burst(
                &mut self.particles,
                self.pos + PLAYER_SIZE * 0.5,
                Color::from_rgba(120, 230, 255, 255),
                14,
                260.0,
            );
        }

        // --- Movement & Physics ---
        if self.dash_timer > 0.0 {
            self.dash_timer -= dt;
            self.vel = self.dash_dir * DASH_SPEED;

            self.trail_spawn_timer -= dt;
            if self.trail_spawn_timer <= 0.0 {
                self.trails.push(TrailGhost {
                    pos: self.pos,
                    life: 0.16,
                });
                self.trail_spawn_timer = 0.025;
            }

            if self.dash_timer <= 0.0 {
                self.vel *= DASH_EXIT_MULT;
            }
        } else {
            let target_vx = input.x * MOVE_SPEED;
            let rate = if self.grounded {
                if input.x != 0.0 {
                    GROUND_ACCEL
                } else {
                    GROUND_FRICTION
                }
            } else {
                if input.x != 0.0 {
                    AIR_ACCEL
                } else {
                    AIR_DRAG
                }
            };
            self.vel.x = approach(self.vel.x, target_vx, rate * dt);

            if self.jump_buffer_timer > 0.0 && self.coyote_timer > 0.0 {
                self.vel.y = JUMP_FORCE;
                self.grounded = false;
                self.coyote_timer = 0.0;
                self.jump_buffer_timer = 0.0;
                spawn_burst(
                    &mut self.particles,
                    vec2(self.pos.x + PLAYER_SIZE.x * 0.5, self.pos.y + PLAYER_SIZE.y),
                    WHITE,
                    8,
                    140.0,
                );
            }

            if !input.jump_held && self.vel.y < 0.0 {
                self.vel.y *= JUMP_CUT_MULT.powf(dt * 12.0);
            }

            let grav = if self.vel.y > 0.0 {
                GRAVITY * FALL_GRAVITY_MULT
            } else {
                GRAVITY
            };
            self.vel.y = (self.vel.y + grav * dt).min(MAX_FALL_SPEED);
        }

        // --- Axis-Separated Collision (with vertical/horizontal insets) ---
        self.pos.x += self.vel.x * dt;
        self.pos.x = self.pos.x.clamp(0.0, ARENA_W - PLAYER_SIZE.x);
        let mut p_rect_x = Rect::new(
            self.pos.x,
            self.pos.y + 2.0,
            PLAYER_SIZE.x,
            PLAYER_SIZE.y - 4.0,
        );
        for plat in &self.platforms {
            if p_rect_x.overlaps(plat) {
                if self.vel.x > 0.0 {
                    self.pos.x = plat.x - PLAYER_SIZE.x;
                } else if self.vel.x < 0.0 {
                    self.pos.x = plat.x + plat.w;
                }
                self.vel.x = 0.0;
                p_rect_x.x = self.pos.x;
            }
        }

        let was_grounded = self.grounded;
        self.grounded = false;
        self.pos.y += self.vel.y * dt;
        let mut p_rect_y = Rect::new(
            self.pos.x + 1.0,
            self.pos.y,
            PLAYER_SIZE.x - 2.0,
            PLAYER_SIZE.y,
        );
        for plat in &self.platforms {
            if p_rect_y.overlaps(plat) {
                if self.vel.y > 0.0 {
                    self.pos.y = plat.y - PLAYER_SIZE.y;
                    self.grounded = true;
                    if !was_grounded && self.vel.y > 260.0 {
                        spawn_burst(
                            &mut self.particles,
                            vec2(self.pos.x + PLAYER_SIZE.x * 0.5, self.pos.y + PLAYER_SIZE.y),
                            Color::from_rgba(200, 210, 230, 255),
                            6,
                            90.0,
                        );
                    }
                } else if self.vel.y < 0.0 {
                    self.pos.y = plat.y + plat.h;
                }
                self.vel.y = 0.0;
                p_rect_y.y = self.pos.y;
            }
        }

        // --- Bounce Pads (Elastic Impulse) ---
        let p_rect = Rect::new(self.pos.x, self.pos.y, PLAYER_SIZE.x, PLAYER_SIZE.y);
        for pad in &self.bounce_pads {
            if p_rect.overlaps(pad) && self.vel.y >= 0.0 {
                self.pos.y = pad.y - PLAYER_SIZE.y;
                self.vel.y = BOUNCE_FORCE;
                self.grounded = false;
                self.can_dash = true;
                self.dash_timer = 0.0;
                self.shake_timer = 0.1;
                spawn_burst(
                    &mut self.particles,
                    vec2(self.pos.x + PLAYER_SIZE.x * 0.5, pad.y),
                    Color::from_rgba(120, 255, 175, 255),
                    14,
                    280.0,
                );
            }
        }

        // --- Dash Reset Orbs ---
        let player_center = self.pos + PLAYER_SIZE * 0.5;
        for orb in &mut self.orbs {
            if orb.respawn_timer > 0.0 {
                orb.respawn_timer -= dt;
            } else if player_center.distance(orb.pos) < orb.radius + PLAYER_SIZE.x * 0.55 {
                orb.respawn_timer = 1.6;
                self.can_dash = true;
                self.dash_cooldown_timer = 0.0;
                self.score += 1;
                self.hitstop_timer = HITSTOP_DURATION;
                self.shake_timer = 0.14;
                spawn_burst(
                    &mut self.particles,
                    orb.pos,
                    Color::from_rgba(255, 210, 75, 255),
                    20,
                    320.0,
                );
            }
        }

        // --- Update Trails & Particles ---
        self.trails.retain_mut(|t| {
            t.life -= dt;
            t.life > 0.0
        });
        self.particles.retain_mut(|p| {
            p.life -= dt;
            p.pos += p.vel * dt;
            p.vel *= 0.94;
            p.life > 0.0
        });
    }
}

fn approach(val: f32, target: f32, max_delta: f32) -> f32 {
    if val < target {
        (val + max_delta).min(target)
    } else if val > target {
        (val - max_delta).max(target)
    } else {
        target
    }
}

fn spawn_burst(particles: &mut Vec<Particle>, pos: Vec2, color: Color, count: usize, speed: f32) {
    for _ in 0..count {
        let angle = rand::gen_range(0.0, std::f32::consts::TAU);
        let mag = rand::gen_range(speed * 0.3, speed);
        particles.push(Particle {
            pos,
            vel: Vec2::new(angle.cos() * mag, angle.sin() * mag),
            life: rand::gen_range(0.18, 0.42),
            max_life: 0.42,
            size: rand::gen_range(3.0, 6.5),
            color,
        });
    }
}
