# Placeholder Assets

This directory is reserved for future game assets:

- `player.png` / `player.glb` – hero character model or sprite sheet
- `enemy.png` / `enemy.glb` – enemy model or sprite sheet
- `bullet.png` – projectile sprite / particle
- `tileset.png` – platform / industrial tile textures
- `bgm.ogg` – looping stage music
- `sfx_shoot.wav`, `sfx_hit.wav`, `sfx_jump.wav` – sound effects

Currently the game uses colored 3D primitives as placeholders. Replace the `draw_cube` calls in `src/main.rs` with textured quads or models once assets are ready.
