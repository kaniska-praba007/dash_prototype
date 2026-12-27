# Core Game Mechanic Prototype (Task 01)

A minimal and modular 2D prototype built in **Rust** with **macroquad**. No menus, no art assets, just a single responsive **jump + 8-directional dash + reset orb** and movement loops.

## Demo Clip

[![Dash & Jump Gameplay Demo](https://img.youtube.com/vi/wV7eu9pn304/maxresdefault.jpg)](https://youtu.be/wV7eu9pn304)

Watch the full clip on YouTube: [youtu.be/wV7eu9pn304](https://youtu.be/wV7eu9pn304)

## How to Run

### Prerequisites
- [Rust & Cargo](https://rustup.rs/) installed

### Run
```bash
git clone [https://github.com/kaniska-praba007/dash_prototype.git](https://github.com/kaniska-praba007/dash_prototype.git)
cd dash_prototype
cargo run --release
```

## Controls
| **Action**          | **Keys**                                                                   |
| ------------------- | -------------------------------------------------------------------------- |
| **Move / Aim Dash** | `A` / `D` or `Left` / `Right` (plus `W`/`S` or `Up`/`Down` for 8-dir dash) |
| **Jump**            | `Space` / `W` / `Up`             |
| **Dash**            | `Shift` / `E` / `X`                                                        |
| **Reset Arena**     | `R`                                                                        |

## Project Structure
```text
src/
├── main.rs      # Window setup, input polling, fixed-timestep accumulator loop
├── config.rs    # All tuned movement, physics, and game-feel constants
├── physics.rs   # World state, timers, movement, collision, reset orbs, particles
└── render.rs    # Pure rendering, inline 8x8 pixel sprite, dash trails, minimal HUD
```

Keeping config.rs, physics.rs, and render.rs separated makes it easy to tweak movement values without touching logic, and keeps physics completely decoupled from drawing code.

## Notes on Core Mechanics & Tuning

All values are in `src/config.rs` so we can experiment them quickly and feel the difference.

### Fixed Timestep (`FIXED_DT = 1.0 / 120.0`)
Instead of advancing physics by the variable frame time, `main.rs`accumulates elapsed time and steps `world.step(...)` at a constant 120 Hz. This ensures jumps and dashes behave identically on 60 Hz, 144 Hz, or lower-FPS machines. One-frame button presses (`jump_pressed`, `dash_pressed`) are buffered in `pending_jump`/`pending_dash` so they are never dropped between frames.

### Responsive Horizontal Movement
- `GROUND_ACCEL` (2800.0) and `GROUND_FRICTION` (2400.0) give crisp starts and stops on platforms.
- `AIR_ACCEL` (1800.0) and `AIR_DRAG` (400.0) loosen control in mid-air so jumps keep momentum while still allowing directional steering.

### Asymmetric Gravity & Variable Jump Height
- `GRAVITY` (1650.0) and `FALL_GRAVITY_MULT` (1.45): Gravity increases by 45% when falling (vel.y > 0.0). This eliminates floaty "moon jumps" and makes landing feel grounded.
- `JUMP_CUT_MULT` (0.45): Releasing the jump key early cuts upward velocity, giving us both short hops and full jumps from the same button.
- Jump Height Math: With `JUMP_FORCE = -700.0` and `GRAVITY = 1650.0`, max height is approx. `v² / (2g) ≈ 148 px`. This was tuned up from -610.0 (i.e. ~112 px), which fell just short of the first platform step (114 px gap).

### Forgiving Platformer Timers
- Coyote Time (0.11s): Allows you to jump slightly after walking off a ledge.
- Jump Buffering (0.11s): Queues a jump if you press Space slightly before touching the ground, firing the instant you land.

### 8-Directional Dash & Reset Orbs
- Pressing Dash locks velocity to `dash_dir * DASH_SPEED (920.0)` for 0.14s.
- When the dash ends, velocity is multiplies by `DASH_EXIT_MULT (0.45)` so you keep smooth exit momentum without overshooting platforms.
- Hitting a glowing yellow Reset Orb refreshes `can_dash` and clears `dash_cooldown_timer`, letting you chain mid-air dashes. Orbs respawn after 1.6s. 

## Notes on Game Feel & Feedback

| **Feedback**                              | **Implementation**                                                     | **Why It Helps**                                               |
| ----------------------------------------- | ---------------------------------------------------------------------- | -------------------------------------------------------------- |
| **Dash Readiness Color**                  | Bright cyan = ready, white = dashing, muted slate = spent              | Player reads dash state instantly without looking at a HUD bar |
| **Inline Pixel Sprite**                   | 8×8 character grid rendered in `render.rs`, flipped via `world.facing` | Zero external assets needed; gives clear directional feedback  |
| **Dash Trail Ghosts**                     | Fading rectangles spawned every `0.025s` during a dash                 | Visually communicates speed and dash trajectory                |
| **Hitstop (`0.045s`)**                    | Brief physics pause when collecting a reset orb                        | Makes orb impacts feel weighty and satisfying                  |
| **Screen Shake (`SHAKE_STRENGTH = 7.0`)** | Random offset applied during render on dash and orb hits               | Adds kinetic punch to sudden velocity changes                  |
| **Particle Bursts**                       | Radial square bursts on jump, hard landing, dash, and orb collect      | Confirms every state transition visually                       |

## Bug Fix & Design Decisions

- **Floor-to-Wall Snap Fix:** Floor contact was falsely triggering horizontal wall collisions when moving Left/Right. Added small insets to the AABB checks (`+2px` vertical on X-axis, `+1px` horizontal on Y-axis) to keep axis resolution clean.
- **Lean Scope:** Left `bounce_pads` empty (`vec![]`) to keep Task 01 focused strictly on the core dash-and-jump loop.
- **Clean Reset (`R`):** Immediately clears timers, particles, trails, hitstop, and orb state for fast iteration.

## Built With 
- 🦀 Rust (Edition 2021)
- macroquad 0.4
