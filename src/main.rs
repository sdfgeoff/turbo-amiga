#![cfg_attr(target_os = "windows", windows_subsystem = "windows")]
mod assets;
mod original;

use macroquad::prelude::*;
use original::Machine;

fn conf() -> Conf {
    Conf {
        window_title: "Turbo".into(),
        window_width: 1056,
        window_height: 696,
        ..Default::default()
    }
}
fn controls(keys: [KeyCode; 5]) -> u32 {
    // The fire switch is active low. Turbo reads the other four bits directly.
    let [up, down, left, right, fire] = keys;
    let held = |key| is_key_down(key) || is_key_pressed(key);
    let mut bits = if held(fire) || fire == KeyCode::Space && held(KeyCode::Enter) {
        0
    } else {
        64
    };
    for (key, flag) in [(up, 4), (down, 1), (left, 8), (right, 2)] {
        if held(key) {
            bits |= flag
        }
    }
    bits
}
#[macroquad::main(conf)]
async fn main() {
    use KeyCode::*;
    let new_game = |two| Machine::new(two, rand::rand());
    rand::srand((get_time() * 1e6) as u64);
    let mut game = new_game(false);
    let mut pixels = vec![0; 352 * 232 * 4];
    game.title();
    game.render(&mut pixels);
    let texture = Texture2D::from_rgba8(352, 232, &pixels);
    texture.set_filter(FilterMode::Nearest);
    let display = |t: &Texture2D| {
        clear_background(BLACK);
        let scale = (screen_width() / 352.).min(screen_height() / 232.);
        let size = vec2(352., 232.) * scale;
        draw_texture_ex(
            t,
            (screen_width() - size.x) / 2.,
            (screen_height() - size.y) / 2.,
            WHITE,
            DrawTextureParams {
                dest_size: Some(size),
                ..Default::default()
            },
        );
    };
    display(&texture);
    next_frame().await;
    let mut audio = assets::Audio::new().await;
    let mut title = true;
    let mut muted = false;
    let time = get_time();
    let mut waiting = 0.;
    let mut pressed = [0; 2];
    loop {
        if is_key_pressed(M) {
            muted = !muted
        }
        let enter = is_key_pressed(Enter) || is_key_pressed(Space);
        let solo = is_key_pressed(Key1);
        let duo = is_key_pressed(Key2);
        if is_key_pressed(F2)
            || (is_key_pressed(Escape) && !game.playing)
            || title && !solo && !duo && (enter || get_time() - time > 4.)
        {
            if !title {
                game = new_game(false);
            }
            game.select();
            title = false;
            waiting = 0.;
            pressed = [0; 2];
        } else if (game.finished && (enter || is_key_pressed(F1)))
            || ((solo || duo) && (title || game.selecting()))
        {
            title = false;
            game = new_game(if game.finished { game.two } else { duo });
            waiting = 0.;
            pressed = [0; 2];
        }
        if muted || game.paused() || !game.playing {
            audio.silence_motors()
        }
        if !title && !game.finished {
            if game.playing {
                if is_key_pressed(P) || is_key_pressed(F1) || is_key_pressed(Escape) {
                    game.pause()
                }
                if is_key_pressed(F10) && !game.paused() {
                    game.abort()
                }
            }
            let keys = [
                controls([Up, Down, Left, Right, Space]),
                controls([W, S, A, D, F]),
            ];
            for i in 0..2 {
                pressed[i] |= keys[i] ^ 64;
            }
            waiting -= get_frame_time().min(0.1);
            if waiting <= 0. {
                game.input = pressed.map(|v| v ^ 64);
                pressed = [0; 2];
                game.run();
                if !muted && !game.paused() {
                    audio.frame(&game.sounds);
                }
                game.sounds.clear();
                game.render(&mut pixels);
                texture.update_from_bytes(352, 232, &pixels);
                // The original decrements the displayed seconds every
                // twelve solo updates. Delays are vertical blank counts.
                waiting += if game.delay != 0 {
                    game.delay as f32 / 60.
                } else if game.playing {
                    1. / 12.
                } else {
                    1. / 60.
                };
                waiting = waiting.max(-0.025);
            }
        }
        display(&texture);
        next_frame().await
    }
}
