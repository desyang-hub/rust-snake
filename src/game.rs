//! GUI 层：macroquad 渲染、主循环、tick 调度与状态机。
//! 核心玩法逻辑在 [crate::core]，本层只负责显示与输入。

use macroquad::prelude::*;

// 注意：prelude 里 `pub use quad_rand as rand` 会遮蔽我们依赖的 rand crate，
// 因此下文用绝对路径 `::rand::...` 显式引用真正的 rand（core.rs 依赖它做食物随机）。
use ::rand::SeedableRng;

use crate::core::{self, Dir, GameState};

/// 网格尺寸与每格像素。
pub const COLS: i32 = 20;
pub const ROWS: i32 = 20;
pub const CELL: f32 = 24.0;

/// 游戏阶段。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    Playing,
    Paused,
    GameOver,
}

/// 窗口内的 UI 状态（与 core 的纯逻辑状态分开）。
struct Ui {
    phase: Phase,
    /// 距离下一次 tick 的剩余时间（秒）。
    tick_left: f32,
}

impl Ui {
    fn new() -> Self {
        Self {
            phase: Phase::Playing,
            tick_left: 0.0,
        }
    }

    /// 当前移动间隔（秒）：随分数加快，下限 0.06s。
    fn tick_interval(&self, score: u32) -> f32 {
        (0.15 - score as f32 * 0.004).max(0.06)
    }
}

/// 把方向键/WASD 映射为 [Dir]，无则 None。
fn key_dir() -> Option<Dir> {
    if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
        Some(Dir::Up)
    } else if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
        Some(Dir::Down)
    } else if is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::A) {
        Some(Dir::Left)
    } else if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::D) {
        Some(Dir::Right)
    } else {
        None
    }
}

/// 用 core::tick 推进一步并同步 UI 阶段。
fn step(ui: &mut Ui, state: &mut GameState, rng: &mut ::rand::rngs::StdRng) {
    let ev = core::tick(rng, state, COLS, ROWS);
    if state.over {
        ui.phase = Phase::GameOver;
    }
    // 吃到食物可在此播放音效等（略）
    let _ = ev;
}

/// 重建一局游戏。
fn restart(ui: &mut Ui, state: &mut GameState, rng: &mut ::rand::rngs::StdRng) {
    *state = core::new_game(rng, COLS, ROWS);
    ui.tick_left = 0.0;
    ui.phase = Phase::Playing;
}

/// 主循环入口，由 [main] 通过 `#[macroquad::main]` 启动。
pub async fn run() {
    let mut ui = Ui::new();
    let mut rng = ::rand::rngs::StdRng::seed_from_u64(::rand::random::<u64>());
    let mut state = core::new_game(&mut rng, COLS, ROWS);

    loop {
        let dt = get_frame_time();

        // 全局重开
        if is_key_pressed(KeyCode::R) {
            restart(&mut ui, &mut state, &mut rng);
        }

        // 暂停 / 继续
        if is_key_pressed(KeyCode::P) {
            match ui.phase {
                Phase::Playing => ui.phase = Phase::Paused,
                Phase::Paused => ui.phase = Phase::Playing,
                Phase::GameOver => {}
            }
        }

        if ui.phase == Phase::Playing {
            if let Some(d) = key_dir() {
                core::set_dir(&mut state, d);
            }
            ui.tick_left -= dt;
            // 允许一帧内补多个 tick（高刷屏 / 卡顿恢复）
            let interval = ui.tick_interval(state.score);
            while ui.tick_left <= 0.0 && !state.over {
                step(&mut ui, &mut state, &mut rng);
                ui.tick_left += interval;
            }
        }

        render(&ui, &state);
        next_frame().await;
    }
}

/// 绘制当前画面。
fn render(ui: &Ui, state: &GameState) {
    let w = (COLS as f32) * CELL;
    let h = (ROWS as f32) * CELL;

    // 背景
    clear_background(Color::from_rgba(30, 33, 40, 255));
    // 网格（淡淡的）
    for x in 0..=COLS {
        draw_line(
            x as f32 * CELL,
            0.0,
            x as f32 * CELL,
            h,
            1.0,
            Color::from_rgba(45, 48, 58, 255),
        );
    }
    for y in 0..=ROWS {
        draw_line(
            0.0,
            y as f32 * CELL,
            w,
            y as f32 * CELL,
            1.0,
            Color::from_rgba(45, 48, 58, 255),
        );
    }

    // 食物
    let f = state.food;
    draw_rectangle(
        f.x as f32 * CELL + 3.0,
        f.y as f32 * CELL + 3.0,
        CELL - 6.0,
        CELL - 6.0,
        Color::from_rgba(220, 60, 60, 255),
    );

    // 蛇身
    for (i, seg) in state.snake.body.iter().enumerate() {
        let color = if i == 0 {
            Color::from_rgba(90, 220, 120, 255)
        } else {
            Color::from_rgba(60, 180, 90, 255)
        };
        draw_rectangle(
            seg.x as f32 * CELL + 2.0,
            seg.y as f32 * CELL + 2.0,
            CELL - 4.0,
            CELL - 4.0,
            color,
        );
    }

    // HUD：分数
    draw_text(&format!("Score: {}", state.score), 12.0, 24.0, 20.0, WHITE);

    // 覆盖层
    match ui.phase {
        Phase::Playing => {}
        Phase::Paused => overlay_text("Paused - press P to resume"),
        Phase::GameOver => {
            overlay_text(&format!("Game Over! Score: {}\nPress R to restart", state.score))
        }
    }
}

fn overlay_text(msg: &str) {
    // 半透明遮罩
    draw_rectangle(
        0.0,
        0.0,
        screen_width(),
        screen_height(),
        Color::from_rgba(0, 0, 0, 150),
    );
    // 居中文字（简单估算宽度）
    let tw = msg.len() as f32 * 11.0;
    draw_text(
        msg,
        (screen_width() - tw) / 2.0,
        screen_height() / 2.0 - 20.0,
        30.0,
        WHITE,
    );
}
