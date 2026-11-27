mod core;
mod game;

use macroquad::prelude::*;

#[macroquad::main(window_conf)]
async fn main() {
    game::run().await;
}

/// 窗口配置：20x20 格，每格 24px => 480x480。
fn window_conf() -> Conf {
    Conf {
        window_title: "Snake".to_owned(),
        window_width: ((game::COLS as f32) * game::CELL) as i32,
        window_height: ((game::ROWS as f32) * game::CELL) as i32,
        ..Default::default()
    }
}
