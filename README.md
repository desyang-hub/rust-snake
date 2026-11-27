# Rust 贪吃蛇（Snake）

使用 [macroquad](https://github.com/not-nos/macroquad) 编写的桌面窗口版贪吃蛇小游戏。纯 Rust，核心逻辑与渲染解耦，核心逻辑带单元测试。

## 运行

```bash
# 开发模式（首次会自动下载 raylib 动态库）
cargo run

# 发布模式（更快）
cargo run --release
```

> 首次 `cargo run` 时 macroquad 会自动从网络下载 raylib 动态库（`raylib.dll` / `libraylib.dylib` / `libraylib.so`）。若网络受限，可手动将对应平台的 raylib 库放到项目根目录或 `target/release/`。这些库已被 `.gitignore` 忽略。

## 操作

| 按键 | 功能 |
| --- | --- |
| 方向键 / WASD | 控制蛇移动 |
| P | 暂停 / 继续 |
| R | 重新开始（随时可用） |

## 玩法

- 吃掉红色食物：分数 +1，蛇身变长，速度略微提升（随分数加快）。
- 撞墙或撞到自己：游戏结束，显示最终分数，按 `R` 重开。

## 架构

```
src/
├── core.rs   # 纯游戏逻辑（网格、移动、碰撞、食物生成），无 GUI 依赖，可单测
├── game.rs   # GUI 层：macroquad 渲染、主循环、tick 调度、状态机（Playing/Paused/GameOver）
└── main.rs   # 入口：#[macroquad::main] 启动窗口
```

核心逻辑与渲染完全解耦：`core.rs` 不依赖任何 GUI 库，所有规则（移动、吃食变长、撞墙/撞自身、禁止 180° 掉头、食物不重叠）都在 `core::tests` 中以单元测试覆盖。

## 测试

```bash
cargo test
```

覆盖：移动、吃食物变长、撞墙、撞自身、禁止 180° 掉头、食物不与蛇身重叠、新局初始状态合法。

## 依赖

- `macroquad 0.4` — 2D 游戏引擎（渲染 / 输入 / 帧循环）
- `rand 0.9` — 食物随机位置
