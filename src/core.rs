//! 纯游戏逻辑，不依赖任何 GUI 库，可脱离渲染单独单元测试。

/// 蛇的移动方向。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    /// 该方向对应的网格位移。
    pub fn delta(self) -> (i32, i32) {
        match self {
            Dir::Up => (0, -1),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }

    /// 相反方向（用于禁止 180° 掉头）。
    pub fn opposite(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }
}

/// 网格坐标。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pos {
    pub x: i32,
    pub y: i32,
}

/// 蛇本身。`body[0]` 为蛇头，`body` 越靠后越是蛇尾。
#[derive(Debug, Clone)]
pub struct Snake {
    pub body: Vec<Pos>,
    pub dir: Dir,
}

impl Snake {
    /// 创建一条长度为 `len`、位于 `(x, y)`、朝 `dir` 方向的蛇。
    /// 蛇身沿 `dir` 的反方向铺开（即头在前、尾在后）。
    pub fn new(x: i32, y: i32, dir: Dir, len: usize) -> Self {
        let (dx, dy) = dir.delta();
        let mut body = Vec::with_capacity(len);
        for i in 0..len {
            // 头部 i=0，向后沿反方向延伸
            body.push(Pos {
                x: x - dx * i as i32,
                y: y - dy * i as i32,
            });
        }
        Snake { body, dir }
    }

    /// 蛇头位置。
    pub fn head(&self) -> Pos {
        self.body[0]
    }

    /// 蛇身是否占据某格。
    pub fn contains(&self, p: Pos) -> bool {
        self.body.contains(&p)
    }
}

/// 一次 tick 的结果事件。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Event {
    /// 普通移动。
    Moved,
    /// 吃到食物。
    AteFood,
    /// 撞墙。
    HitWall,
    /// 撞到自己。
    HitSelf,
}

/// 整局游戏状态。
#[derive(Debug, Clone)]
pub struct GameState {
    pub snake: Snake,
    pub food: Pos,
    pub score: u32,
    pub over: bool,
}

/// 在网格内随机生成一个不与蛇身重叠的食物位置。
/// 若蛇已铺满整个网格（理论上不可能），回退到 (0,0)。
pub fn spawn_food<R: rand::Rng>(rng: &mut R, snake: &Snake, cols: i32, rows: i32) -> Pos {
    let area = (cols * rows) as usize;
    let occupied = snake.body.len();
    if area <= occupied {
        return Pos { x: 0, y: 0 };
    }
    loop {
        let p = Pos {
            x: rng.random_range(0..cols),
            y: rng.random_range(0..rows),
        };
        if !snake.contains(p) {
            return p;
        }
    }
}

/// 新建一局游戏：蛇位于网格中偏左中部，朝右。
pub fn new_game<R: rand::Rng>(mut rng: R, cols: i32, rows: i32) -> GameState {
    let start = Pos {
        x: cols / 3,
        y: rows / 2,
    };
    let snake = Snake::new(start.x, start.y, Dir::Right, 3);
    let food = spawn_food(&mut rng, &snake, cols, rows);
    GameState {
        snake,
        food,
        score: 0,
        over: false,
    }
}

/// 设置蛇的方向；若与当前方向相反（180° 掉头）则忽略。
pub fn set_dir(state: &mut GameState, dir: Dir) {
    if dir == state.snake.dir.opposite() {
        return; // 禁止 180° 掉头
    }
    state.snake.dir = dir;
}

/// 推进游戏一步，返回本步事件。若游戏已结束则直接返回 `Moved`（不改变状态）。
pub fn tick<R: rand::Rng>(mut rng: R, state: &mut GameState, cols: i32, rows: i32) -> Event {
    if state.over {
        return Event::Moved;
    }

    let (dx, dy) = state.snake.dir.delta();
    let head = state.snake.head();
    let new_head = Pos {
        x: head.x + dx,
        y: head.y + dy,
    };

    // 撞墙
    if new_head.x < 0 || new_head.x >= cols || new_head.y < 0 || new_head.y >= rows {
        state.over = true;
        return Event::HitWall;
    }

    // 撞到自己。注意：本步蛇尾会移动开（除非吃到食物），
    // 因此"将要变空"的尾格不算碰撞，这里用 body[1..] 判断（排除即将离开的尾）。
    // 若本步会吃到食物，尾不会离开，则整个 body 都算碰撞。
    let will_eat = new_head == state.food;
    let check_body = if will_eat {
        &state.snake.body[..]
    } else {
        &state.snake.body[..state.snake.body.len() - 1]
    };
    if check_body.contains(&new_head) {
        state.over = true;
        return Event::HitSelf;
    }

    // 移动：蛇头前移
    state.snake.body.insert(0, new_head);

    if will_eat {
        // 吃到食物：蛇不缩短（保留尾），分数+1，生成新食物
        state.score += 1;
        state.food = spawn_food(&mut rng, &state.snake, cols, rows);
        Event::AteFood
    } else {
        // 普通移动：去掉尾
        state.snake.body.pop();
        Event::Moved
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rand::rngs::StdRng;
    use rand::SeedableRng;

    const COLS: i32 = 10;
    const ROWS: i32 = 10;

    fn rng(seed: u64) -> StdRng {
        StdRng::seed_from_u64(seed)
    }

    #[test]
    fn dir_delta_is_consistent() {
        assert_eq!(Dir::Up.delta(), (0, -1));
        assert_eq!(Dir::Down.delta(), (0, 1));
        assert_eq!(Dir::Left.delta(), (-1, 0));
        assert_eq!(Dir::Right.delta(), (1, 0));
    }

    #[test]
    fn opposite_is_symmetric() {
        for d in [Dir::Up, Dir::Down, Dir::Left, Dir::Right] {
            assert_eq!(d.opposite().opposite(), d);
        }
    }

    #[test]
    fn snake_new_layouts_head_and_tail() {
        let s = Snake::new(5, 5, Dir::Right, 3);
        assert_eq!(s.head(), Pos { x: 5, y: 5 });
        // 朝右，尾在头左边
        assert_eq!(s.body[1], Pos { x: 4, y: 5 });
        assert_eq!(s.body[2], Pos { x: 3, y: 5 });
    }

    #[test]
    fn tick_moves_forward() {
        let mut g = GameState {
            snake: Snake::new(2, 2, Dir::Right, 2),
            food: Pos { x: 9, y: 9 },
            score: 0,
            over: false,
        };
        let ev = tick(rng(1), &mut g, COLS, ROWS);
        assert_eq!(ev, Event::Moved);
        assert_eq!(g.snake.head(), Pos { x: 3, y: 2 });
        // 长度不变
        assert_eq!(g.snake.body.len(), 2);
    }

    #[test]
    fn tick_eats_food_and_grows() {
        let mut g = GameState {
            snake: Snake::new(2, 2, Dir::Right, 2),
            food: Pos { x: 3, y: 2 },
            score: 0,
            over: false,
        };
        let ev = tick(rng(1), &mut g, COLS, ROWS);
        assert_eq!(ev, Event::AteFood);
        assert_eq!(g.snake.head(), Pos { x: 3, y: 2 });
        assert_eq!(g.score, 1);
        // 吃到食物后长度 +1
        assert_eq!(g.snake.body.len(), 3);
    }

    #[test]
    fn tick_hits_wall() {
        let mut g = GameState {
            snake: Snake::new(COLS - 1, 2, Dir::Right, 2),
            food: Pos { x: 0, y: 9 },
            score: 0,
            over: false,
        };
        let ev = tick(rng(1), &mut g, COLS, ROWS);
        assert_eq!(ev, Event::HitWall);
        assert!(g.over);
    }

    #[test]
    fn tick_hits_self() {
        // 构造一条头即将撞回自己身体的蛇
        let mut g = GameState {
            snake: Snake {
                body: vec![
                    Pos { x: 3, y: 2 },
                    Pos { x: 3, y: 3 },
                    Pos { x: 4, y: 3 },
                    Pos { x: 4, y: 2 },
                ],
                dir: Dir::Up,
            },
            food: Pos { x: 0, y: 9 },
            score: 0,
            over: false,
        };
        // 头 (3,2) 朝上 -> (3,1)，不撞。改为朝下：头(3,2)->(3,3) 撞身体
        g.snake.dir = Dir::Down;
        let ev = tick(rng(1), &mut g, COLS, ROWS);
        assert_eq!(ev, Event::HitSelf);
        assert!(g.over);
    }

    #[test]
    fn set_dir_ignores_180() {
        let mut g = GameState {
            snake: Snake::new(2, 2, Dir::Right, 2),
            food: Pos { x: 0, y: 9 },
            score: 0,
            over: false,
        };
        set_dir(&mut g, Dir::Left); // 与 Right 相反，应被忽略
        assert_eq!(g.snake.dir, Dir::Right);
        set_dir(&mut g, Dir::Up); // 合法
        assert_eq!(g.snake.dir, Dir::Up);
    }

    #[test]
    fn spawn_food_avoids_snake() {
        let snake = Snake::new(0, 0, Dir::Right, 50);
        let mut r = rng(42);
        for _ in 0..100 {
            let p = spawn_food(&mut r, &snake, COLS, ROWS);
            assert!(!snake.contains(p), "food spawned on snake body: {p:?}");
        }
    }

    #[test]
    fn new_game_has_valid_start() {
        let mut r = rng(7);
        let g = new_game(&mut r, COLS, ROWS);
        assert!(!g.over);
        assert_eq!(g.score, 0);
        assert!(!g.snake.contains(g.food), "initial food on snake");
        assert!(g.snake.body.len() >= 1);
    }
}
