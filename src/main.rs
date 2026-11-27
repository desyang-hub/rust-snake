mod core;
mod game;

use macroquad::prelude::*;

#[macroquad::main(window_conf)]
async fn main() {
    game::run().await;
}

/// 窗口配置：20x20 格，每格 24px => 480x480。
/// high_dpi: true 让 miniquad 按系统 DPI 正确缩放，
/// 保证 draw_text 等逻辑坐标在不同 DPI 显示器上位置一致（避免文字偏到窗口外）。
fn window_conf() -> Conf {
    Conf {
        window_title: "Snake".to_owned(),
        window_width: ((game::COLS as f32) * game::CELL) as i32,
        window_height: ((game::ROWS as f32) * game::CELL) as i32,
        high_dpi: true,
        ..Default::default()
    }
}
