use macroquad::prelude::*;

const GRAVITY: f32 = -28.0;
const JUMP_VEL: f32 = 10.0;
const MOVE_SPEED: f32 = 5.0;
const BULLET_SPEED: f32 = 14.0;
const SHOOT_COOLDOWN: f32 = 0.22;
const INVULN_TIME: f32 = 1.0;

struct Platform {
    pos: Vec3,
    size: Vec3,
    color: Color,
}

impl Platform {
    fn aabb(&self) -> (Vec3, Vec3) {
        let half = self.size * 0.5;
        (self.pos - half, self.pos + half)
    }
}

struct Player {
    pos: Vec3,
    vel: Vec3,
    size: Vec3,
    facing: f32,
    health: i32,
    on_ground: bool,
    shoot_timer: f32,
    invuln: f32,
}

impl Player {
    fn aabb(&self) -> (Vec3, Vec3) {
        let half = self.size * 0.5;
        (self.pos - half, self.pos + half)
    }
}

struct Enemy {
    pos: Vec3,
    size: Vec3,
    start_x: f32,
    end_x: f32,
    speed: f32,
    dir: f32,
    health: i32,
}

impl Enemy {
    fn aabb(&self) -> (Vec3, Vec3) {
        let half = self.size * 0.5;
        (self.pos - half, self.pos + half)
    }
}

struct Bullet {
    pos: Vec3,
    vel: Vec3,
    life: f32,
    size: Vec3,
}

impl Bullet {
    fn aabb(&self) -> (Vec3, Vec3) {
        let half = self.size * 0.5;
        (self.pos - half, self.pos + half)
    }
}

fn aabb_intersect(a_min: Vec3, a_max: Vec3, b_min: Vec3, b_max: Vec3) -> bool {
    a_min.x < b_max.x
        && a_max.x > b_min.x
        && a_min.y < b_max.y
        && a_max.y > b_min.y
        && a_min.z < b_max.z
        && a_max.z > b_min.z
}

fn build_level() -> (Vec<Platform>, Vec<Enemy>, f32) {
    let mut platforms = Vec::new();
    let mut enemies = Vec::new();

    // ground segments with gaps
    platforms.push(Platform {
        pos: Vec3::new(6.0, -0.5, 0.0),
        size: Vec3::new(14.0, 1.0, 6.0),
        color: DARKGRAY,
    });
    platforms.push(Platform {
        pos: Vec3::new(22.0, -0.5, 0.0),
        size: Vec3::new(10.0, 1.0, 6.0),
        color: DARKGRAY,
    });
    platforms.push(Platform {
        pos: Vec3::new(35.0, -0.5, 0.0),
        size: Vec3::new(12.0, 1.0, 6.0),
        color: DARKGRAY,
    });
    platforms.push(Platform {
        pos: Vec3::new(52.0, -0.5, 0.0),
        size: Vec3::new(18.0, 1.0, 6.0),
        color: DARKGRAY,
    });

    // floating platforms
    let float_platforms = [
        (14.0, 2.5, 4.0, 0.4),
        (21.0, 4.5, 5.0, 0.4),
        (30.0, 2.8, 4.0, 0.4),
        (40.0, 4.2, 4.0, 0.4),
        (46.0, 2.5, 5.0, 0.4),
    ];
    for (x, y, w, h) in float_platforms {
        platforms.push(Platform {
            pos: Vec3::new(x, y - h * 0.5, 0.0),
            size: Vec3::new(w, h, 6.0),
            color: GRAY,
        });
    }

    // enemies on patrol
    enemies.push(Enemy {
        pos: Vec3::new(12.0, 1.15, 0.0),
        size: Vec3::new(0.7, 0.9, 0.6),
        start_x: 10.5,
        end_x: 13.5,
        speed: 1.4,
        dir: 1.0,
        health: 2,
    });
    enemies.push(Enemy {
        pos: Vec3::new(21.0, 3.15, 0.0),
        size: Vec3::new(0.7, 0.9, 0.6),
        start_x: 19.0,
        end_x: 23.0,
        speed: 1.2,
        dir: 1.0,
        health: 2,
    });
    enemies.push(Enemy {
        pos: Vec3::new(36.0, 0.95, 0.0),
        size: Vec3::new(0.7, 0.9, 0.6),
        start_x: 33.0,
        end_x: 39.0,
        speed: 1.6,
        dir: -1.0,
        health: 3,
    });
    enemies.push(Enemy {
        pos: Vec3::new(46.0, 1.15, 0.0),
        size: Vec3::new(0.7, 0.9, 0.6),
        start_x: 44.0,
        end_x: 48.0,
        speed: 1.3,
        dir: 1.0,
        health: 2,
    });

    let goal_x = 58.0;
    (platforms, enemies, goal_x)
}

fn reset_game() -> (Player, Vec<Platform>, Vec<Enemy>, Vec<Bullet>, f32, i32, GameState) {
    let (platforms, enemies, goal_x) = build_level();
    let player = Player {
        pos: Vec3::new(0.0, 0.55, 0.0),
        vel: Vec3::ZERO,
        size: Vec3::new(0.6, 1.0, 0.5),
        facing: 1.0,
        health: 3,
        on_ground: false,
        shoot_timer: 0.0,
        invuln: 0.0,
    };
    (
        player,
        platforms,
        enemies,
        Vec::new(),
        goal_x,
        0,
        GameState::Playing,
    )
}

#[derive(PartialEq)]
enum GameState {
    Playing,
    Won,
    GameOver,
}

fn resolve_x(player: &mut Player, platforms: &[Platform], dx: f32) {
    if dx == 0.0 {
        return;
    }
    player.pos.x += dx;
    let (p_min, p_max) = player.aabb();
    for plat in platforms.iter() {
        let (b_min, b_max) = plat.aabb();
        if aabb_intersect(p_min, p_max, b_min, b_max) {
            if dx > 0.0 {
                player.pos.x = b_min.x - player.size.x * 0.5;
            } else {
                player.pos.x = b_max.x + player.size.x * 0.5;
            }
            player.vel.x = 0.0;
        }
    }
}

fn resolve_y(player: &mut Player, platforms: &[Platform], dy: f32) {
    if dy == 0.0 {
        return;
    }
    player.pos.y += dy;
    let (p_min, p_max) = player.aabb();
    for plat in platforms.iter() {
        let (b_min, b_max) = plat.aabb();
        if aabb_intersect(p_min, p_max, b_min, b_max) {
            if dy > 0.0 {
                // hit underside / moving up
                player.pos.y = b_min.y - player.size.y * 0.5;
                player.vel.y = 0.0;
            } else {
                // landed
                player.pos.y = b_max.y + player.size.y * 0.5;
                player.vel.y = 0.0;
                player.on_ground = true;
            }
        }
    }
}

fn update_player(player: &mut Player, platforms: &[Platform], dt: f32) {
    let mut input_x: f32 = 0.0;
    if is_key_down(KeyCode::A) || is_key_down(KeyCode::Left) {
        input_x -= 1.0;
    }
    if is_key_down(KeyCode::D) || is_key_down(KeyCode::Right) {
        input_x += 1.0;
    }
    if input_x != 0.0 {
        player.facing = input_x.signum();
    }

    player.vel.x = input_x * MOVE_SPEED;

    if player.invuln > 0.0 {
        player.invuln -= dt;
    }
    if player.shoot_timer > 0.0 {
        player.shoot_timer -= dt;
    }

    // jump
    if is_key_pressed(KeyCode::Space) || is_key_pressed(KeyCode::W) || is_key_pressed(KeyCode::Up) {
        if player.on_ground {
            player.vel.y = JUMP_VEL;
            player.on_ground = false;
        }
    }

    // gravity
    player.vel.y += GRAVITY * dt;

    // move x
    resolve_x(player, platforms, player.vel.x * dt);
    // move y
    player.on_ground = false;
    resolve_y(player, platforms, player.vel.y * dt);

    // keep z locked
    player.pos.z = 0.0;
}

fn update_enemies(enemies: &mut [Enemy], dt: f32) {
    for e in enemies.iter_mut() {
        if e.health <= 0 {
            continue;
        }
        e.pos.x += e.dir * e.speed * dt;
        if e.pos.x > e.end_x {
            e.pos.x = e.end_x;
            e.dir = -1.0;
        } else if e.pos.x < e.start_x {
            e.pos.x = e.start_x;
            e.dir = 1.0;
        }
        e.pos.z = 0.0;
    }
}

fn update_bullets(
    bullets: &mut Vec<Bullet>,
    platforms: &[Platform],
    enemies: &mut [Enemy],
    score: &mut i32,
    dt: f32,
) {
    bullets.retain_mut(|b| {
        b.life -= dt;
        if b.life <= 0.0 {
            return false;
        }
        b.pos += b.vel * dt;

        let (b_min, b_max) = b.aabb();
        for plat in platforms.iter() {
            let (p_min, p_max) = plat.aabb();
            if aabb_intersect(b_min, b_max, p_min, p_max) {
                return false;
            }
        }
        for e in enemies.iter_mut() {
            if e.health <= 0 {
                continue;
            }
            let (e_min, e_max) = e.aabb();
            if aabb_intersect(b_min, b_max, e_min, e_max) {
                e.health -= 1;
                if e.health <= 0 {
                    *score += 100;
                }
                return false;
            }
        }
        true
    });
}

fn player_hit(player: &mut Player, enemy: &Enemy) {
    if player.invuln > 0.0 || player.health <= 0 {
        return;
    }
    player.health -= 1;
    player.invuln = INVULN_TIME;
    let knock = (player.pos - enemy.pos).normalize_or_zero();
    player.vel.x = knock.x * 6.0;
    player.vel.y = 4.0;
    player.on_ground = false;
}

#[macroquad::main("Mega Man 3D Platformer")]
async fn main() {
    let (mut player, platforms, mut enemies, mut bullets, goal_x, mut score, mut state) =
        reset_game();

    loop {
        let dt = get_frame_time();

        if is_key_pressed(KeyCode::R) {
            (player, _, enemies, bullets, _, score, state) = reset_game();
        }

        if state == GameState::Playing {
            update_player(&mut player, &platforms, dt);
            update_enemies(&mut enemies, dt);
            update_bullets(&mut bullets, &platforms, &mut enemies, &mut score, dt);

            // shooting
            if is_key_down(KeyCode::K) || is_key_down(KeyCode::J) {
                if player.shoot_timer <= 0.0 {
                    player.shoot_timer = SHOOT_COOLDOWN;
                    bullets.push(Bullet {
                        pos: player.pos + Vec3::new(player.facing * 0.7, 0.25, 0.3),
                        vel: Vec3::new(player.facing * BULLET_SPEED, 0.0, 0.0),
                        life: 1.5,
                        size: Vec3::new(0.25, 0.15, 0.15),
                    });
                }
            }

            // enemy collisions
            for e in enemies.iter() {
                if e.health > 0 {
                    let (e_min, e_max) = e.aabb();
                    let (p_min, p_max) = player.aabb();
                    if aabb_intersect(p_min, p_max, e_min, e_max) {
                        player_hit(&mut player, e);
                    }
                }
            }

            // fall / death check
            if player.pos.y < -8.0 {
                player.health = 0;
            }
            if player.health <= 0 {
                state = GameState::GameOver;
            }

            // win check
            if player.pos.x >= goal_x {
                state = GameState::Won;
            }
        }

        // camera
        let cam_pos = Vec3::new(player.pos.x - 7.0, player.pos.y + 6.5, 12.0);
        let target = player.pos + Vec3::new(2.0, 0.5, 0.0);
        set_camera(&Camera3D {
            position: cam_pos,
            target,
            up: Vec3::new(0.0, 1.0, 0.0),
            fovy: 60.0_f32.to_radians(),
            aspect: Some(screen_width() / screen_height()),
            projection: Projection::Perspective,
            render_target: None,
            viewport: None,
            z_near: 0.01,
            z_far: 100.0,
        });

        clear_background(SKYBLUE);

        // world grid
        draw_grid(80, 1.0, Color::new(0.3, 0.3, 0.3, 0.5), DARKGRAY);

        // platforms
        for plat in platforms.iter() {
            draw_cube(plat.pos, plat.size, None, plat.color);
        }

        // goal marker
        draw_cube(
            Vec3::new(goal_x, 1.5, 0.0),
            Vec3::new(0.8, 3.0, 0.8),
            None,
            YELLOW,
        );

        // enemies
        for e in enemies.iter() {
            if e.health > 0 {
                draw_cube(e.pos, e.size, None, RED);
                draw_cube_wires(e.pos, e.size, BLACK);
            }
        }

        // bullets
        for b in bullets.iter() {
            draw_cube(b.pos, b.size, None, YELLOW);
        }

        // player
        let player_color = if player.invuln > 0.0 && (get_time() as f32 * 10.0).sin() > 0.0 {
            Color::new(0.0, 0.6, 1.0, 0.5)
        } else {
            Color::new(0.0, 0.6, 1.0, 1.0)
        };
        draw_cube(player.pos, player.size, None, player_color);
        // eyes / buster arm
        let arm_pos = player.pos
            + Vec3::new(player.facing * 0.35, 0.1, 0.25);
        draw_cube(arm_pos, Vec3::new(0.25, 0.25, 0.1), None, Color::new(0.2, 0.2, 0.2, 1.0));

        set_default_camera();

        // UI
        draw_text(
            &format!("HP: {}/{}", player.health.max(0), 3),
            20.0,
            40.0,
            30.0,
            BLACK,
        );
        draw_text(&format!("Score: {}", score), 20.0, 75.0, 30.0, BLACK);
        draw_text(
            "A/D move | Space jump | K shoot | R reset",
            20.0,
            screen_height() - 30.0,
            24.0,
            BLACK,
        );

        if state == GameState::Won {
            let msg = "STAGE CLEAR! Press R";
            let width = measure_text(msg, None, 48, 1.0);
            draw_text(
                msg,
                (screen_width() - width.width) * 0.5,
                screen_height() * 0.5,
                48.0,
                DARKGREEN,
            );
        } else if state == GameState::GameOver {
            let msg = "GAME OVER - Press R";
            let width = measure_text(msg, None, 48, 1.0);
            draw_text(
                msg,
                (screen_width() - width.width) * 0.5,
                screen_height() * 0.5,
                48.0,
                RED,
            );
        }

        next_frame().await;
    }
}
