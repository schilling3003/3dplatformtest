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

The game uses 2D pixel-art sprites drawn as 3D billboards inside a side-scrolling 3D world:

- `assets/player.png` – blue Mega Man-style hero sprite (with a runtime-flipped left-facing variant).
- `assets/enemy.png` – red Metool-style enemy sprite.
- `assets/bullet.png` – yellow energy-shot sprite.
- `assets/platform.png` – industrial metal platform texture.
- `assets/background.png` – dark factory skyline backdrop.

The `assets/` directory also contains a `README.md` with notes on replacing these generated placeholders with final art, models, music, and SFX.
