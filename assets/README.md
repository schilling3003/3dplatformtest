# Placeholder Assets

These generated placeholder assets are used by `src/main.rs` to give the prototype a Mega Man-style look. Replace them with final art/audio as the project grows.

## Current placeholders

- `player.png` – blue hero sprite facing right. The game creates a left-facing variant at runtime by flipping the image, so only one file is needed.
- `enemy.png` – red Metool-style enemy sprite.
- `bullet.png` – yellow energy shot / Mega Buster projectile.
- `platform.png` – industrial metal platform texture applied to the 3D cubes.
- `background.png` – dark factory/city skyline backdrop drawn as a distant billboard.

## Future assets

- `player_left.png` / `player_right.png` – separate directional sprites (optional).
- `player.glb` / `enemy.glb` – 3D character models (would replace billboards).
- `tileset.png` – seamless, repeatable platform tileset.
- `bgm.ogg` – looping stage music.
- `sfx_shoot.wav`, `sfx_hit.wav`, `sfx_jump.wav`, `sfx_explode.wav` – sound effects.

Replace the generated files in this directory with your final assets; the filenames are already wired into the loader in `src/main.rs`.
