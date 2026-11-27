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

/// 结算页"重新开始"按钮的尺寸（居中绘制，位置由 [restart_button_rect] 计算）。
const RESTART_BTN_W: f32 = 200.0;
const RESTART_BTN_H: f32 = 48.0;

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
    core::tick(rng, state, COLS, ROWS);
    if state.over {
        ui.phase = Phase::GameOver;
    }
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

    // 加载支持中文的字体（Windows 黑体）。macroquad 默认字体 ProggyClean 只含 ASCII，
    // 中文会显示为空白。加载失败（非 Windows / 字体缺失）则回退默认字体，
    // 此时关键文字用英文保证可读。
    match load_ttf_font("C:\\Windows\\Fonts\\simhei.ttf").await {
        Ok(font) => set_default_font(font),
        Err(e) => eprintln!("未能加载中文字体，使用默认字体: {e}"),
    }

    loop {
        let dt = get_frame_time();

        // 重开：按 R，或在结算页点击"重新开始"按钮
        let mut do_restart = is_key_pressed(KeyCode::R);
        if ui.phase == Phase::GameOver && is_mouse_button_pressed(MouseButton::Left) {
            let (mx, my) = mouse_position();
            if let Some((bx, by)) = restart_button_rect() {
                if mx >= bx && mx <= bx + RESTART_BTN_W && my >= by && my <= by + RESTART_BTN_H {
                    do_restart = true;
                }
            }
        }
        if do_restart {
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
        Phase::GameOver => draw_game_over(state.score),
    }
}

/// 结算页：半透明遮罩 + 居中的得分面板 + "重新开始"按钮。
fn draw_game_over(score: u32) {
    let sw = screen_width();
    let sh = screen_height();

    // 半透明遮罩
    draw_rectangle(0.0, 0.0, sw, sh, Color::from_rgba(0, 0, 0, 170));

    // 居中面板
    let panel_w = 320.0;
    let panel_h = 220.0;
    let px = (sw - panel_w) / 2.0;
    let py = (sh - panel_h) / 2.0;
    draw_rectangle(px, py, panel_w, panel_h, Color::from_rgba(40, 44, 54, 255));
    draw_rectangle_lines(px, py, panel_w, panel_h, 2.0, Color::from_rgba(90, 220, 120, 255));

    // 标题
    centered_text("Game Over", sw, py + 30.0, 34.0, Color::from_rgba(220, 60, 60, 255));

    // 得分
    centered_text(&format!("Score: {}", score), sw, py + 80.0, 28.0, WHITE);

    // "重新开始"按钮
    if let Some((bx, by)) = restart_button_rect() {
        let (mx, my) = mouse_position();
        let hover = mx >= bx && mx <= bx + RESTART_BTN_W && my >= by && my <= by + RESTART_BTN_H;
        let bg = if hover {
            Color::from_rgba(70, 150, 90, 255)
        } else {
            Color::from_rgba(60, 130, 80, 255)
        };
        draw_rectangle(bx, by, RESTART_BTN_W, RESTART_BTN_H, bg);
        draw_rectangle_lines(bx, by, RESTART_BTN_W, RESTART_BTN_H, 2.0, Color::from_rgba(120, 240, 150, 255));
        // 按钮文字用英文：即使中文字体加载失败也保证可读
        centered_text("Restart", bx + RESTART_BTN_W / 2.0, by + 14.0, 22.0, WHITE);
    }

    // 底部提示
    centered_text("按 R 或点击按钮重新开始", sw, py + panel_h - 28.0, 16.0, Color::from_rgba(180, 180, 180, 255));
}

/// 计算"重新开始"按钮左上角坐标（窗口内居中，位于得分面板下方区域）。
fn restart_button_rect() -> Option<(f32, f32)> {
    let sw = screen_width();
    let sh = screen_height();
    let bx = (sw - RESTART_BTN_W) / 2.0;
    let by = (sh + 60.0) / 2.0; // 面板中心偏下
    Some((bx, by))
}

/// 在 `cx` 水平居中绘制一行文字（用 draw_text 返回的真实宽度居中，避免估算误差）。
fn centered_text(msg: &str, cx: f32, y: f32, font_size: f32, color: Color) {
    if msg.is_empty() {
        return;
    }
    // 先测量真实宽度（draw_text 返回 TextDimensions，含真实像素宽）
    let dims = draw_text(msg, 0.0, 0.0, font_size, Color::from_rgba(0, 0, 0, 0));
    let x = cx - dims.width / 2.0;
    draw_text(msg, x, y, font_size, color);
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
