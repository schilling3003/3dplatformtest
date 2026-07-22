# Mega Man 3D Platformer

A native 3D side-scrolling platformer inspired by the classic *Mega Man* games. Built with Rust and [macroquad](https://github.com/not-fl3/macroquad), it runs as a self-contained native executable.

## Gameplay

- Move left/right with **A** / **D** (or arrow keys).
- Jump with **Space**.
- Shoot with **K**.
- Reset the stage with **R**.

Run, jump across gaps, dodge or destroy patrolling enemies, and reach the yellow goal marker at the end of the stage.

## Build & Run

Requires a stable Rust toolchain and a working OpenGL / desktop environment.

```bash
cargo run
```

For a release build:

```bash
cargo build --release
./target/release/megaman3d
```

## Visual Style

The prototype uses colored 3D primitives (blue hero, red enemies, yellow projectiles, industrial platforms) to capture a retro *Mega Man* feel. Placeholder texture and audio assets can be added under `assets/` and wired into the renderer as the project grows.
