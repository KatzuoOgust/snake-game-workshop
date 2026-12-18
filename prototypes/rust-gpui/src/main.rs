use std::time::Duration;

use gpui::{
    actions, canvas, div, fill, point, px, rgb, rgba, size, App, Bounds, KeyBinding,
    QuitMode, WeakEntity, Window, WindowBounds, WindowOptions, prelude::*,
};
use gpui_platform::application;

actions!(snake, [TurnUp, TurnDown, TurnLeft, TurnRight, TogglePause, Restart]);

const GRID: usize = 20;
const TICK_MS: u64 = 120;
const BOARD: f32 = 400.0;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Dir {
    Up,
    Down,
    Left,
    Right,
}

impl Dir {
    fn delta(self) -> (isize, isize) {
        match self {
            Dir::Up => (0, -1),
            Dir::Down => (0, 1),
            Dir::Left => (-1, 0),
            Dir::Right => (1, 0),
        }
    }

    fn opposite(self) -> Dir {
        match self {
            Dir::Up => Dir::Down,
            Dir::Down => Dir::Up,
            Dir::Left => Dir::Right,
            Dir::Right => Dir::Left,
        }
    }
}

struct SnakeGame {
    snake: Vec<(usize, usize)>,
    dir: Dir,
    food: (usize, usize),
    score: usize,
    game_over: bool,
    paused: bool,
    rng: u64,
}

impl SnakeGame {
    fn new() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        let mut game = Self {
            snake: vec![(9, 10), (8, 10), (7, 10)],
            dir: Dir::Right,
            food: (15, 10),
            score: 0,
            game_over: false,
            paused: false,
            rng: seed | 1,
        };
        game.spawn_food();
        game
    }

    fn next_rand(&mut self) -> u64 {
        self.rng = self
            .rng
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        self.rng
    }

    fn spawn_food(&mut self) {
        loop {
            let x = (self.next_rand() % GRID as u64) as usize;
            let y = (self.next_rand() % GRID as u64) as usize;
            if !self.snake.contains(&(x, y)) {
                self.food = (x, y);
                break;
            }
        }
    }

    fn restart(&mut self) {
        *self = Self::new();
    }

    fn turn(&mut self, dir: Dir) {
        if dir != self.dir.opposite() {
            self.dir = dir;
        }
    }

    fn tick(&mut self) {
        if self.game_over || self.paused {
            return;
        }
        let (dx, dy) = self.dir.delta();
        let (hx, hy) = self.snake[0];
        let nx = hx as isize + dx;
        let ny = hy as isize + dy;
        if nx < 0 || ny < 0 || nx >= GRID as isize || ny >= GRID as isize {
            self.game_over = true;
            return;
        }
        let new_head = (nx as usize, ny as usize);
        if self.snake.contains(&new_head) {
            self.game_over = true;
            return;
        }
        self.snake.insert(0, new_head);
        if new_head == self.food {
            self.score += 1;
            self.spawn_food();
        } else {
            self.snake.pop();
        }
    }
}

impl Render for SnakeGame {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        let snake = self.snake.clone();
        let food = self.food;
        let game_over = self.game_over;
        let paused = self.paused;
        let score = self.score;

        div()
            .size_full()
            .bg(rgb(0x0f1115))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap_2()
            .child(
                div()
                    .text_color(rgb(0x6ee07a))
                    .text_lg()
                    .child(format!("score {score}")),
            )
            .child(
                canvas(
                    move |_bounds, _window, _cx| {},
                    move |bounds, _, window, _cx| {
                        window.paint_quad(fill(bounds, rgb(0x171a21)));
                        let x0 = bounds.origin.x.as_f32();
                        let y0 = bounds.origin.y.as_f32();
                        let cw = bounds.size.width.as_f32() / GRID as f32;
                        let ch = bounds.size.height.as_f32() / GRID as f32;
                        let cell = |x: usize, y: usize| Bounds {
                            origin: point(px(x0 + x as f32 * cw), px(y0 + y as f32 * ch)),
                            size: size(px(cw - 1.0), px(ch - 1.0)),
                        };
                        window.paint_quad(fill(cell(food.0, food.1), rgb(0xf08080)));
                        for (i, &(x, y)) in snake.iter().enumerate() {
                            let color = if i == 0 { rgb(0x6ee07a) } else { rgb(0x3d9b50) };
                            window.paint_quad(fill(cell(x, y), color));
                        }
                        if game_over || paused {
                            window.paint_quad(fill(bounds, rgba(0x00000080)));
                        }
                    },
                )
                .size(px(BOARD)),
            )
            .child(
                div()
                    .text_color(rgb(0x6b7280))
                    .text_sm()
                    .child("arrows / wasd steer · space pause · enter restart"),
            )
    }
}

fn update_game(weak: &WeakEntity<SnakeGame>, cx: &mut App, f: impl FnOnce(&mut SnakeGame)) {
    if let Some(game) = weak.upgrade() {
        game.update(cx, |game, cx| {
            f(game);
            cx.notify();
        });
    }
}

fn main() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            cx.bind_keys([
                KeyBinding::new("up", TurnUp, None),
                KeyBinding::new("down", TurnDown, None),
                KeyBinding::new("left", TurnLeft, None),
                KeyBinding::new("right", TurnRight, None),
                KeyBinding::new("space", TogglePause, None),
                KeyBinding::new("enter", Restart, None),
            ]);

            let game = cx.new(|_cx| SnakeGame::new());
            let weak = game.downgrade();

            {
                let weak = weak.clone();
                cx.spawn(async move |cx| {
                    loop {
                        cx.background_executor()
                            .timer(Duration::from_millis(TICK_MS))
                            .await;
                        let Some(game) = weak.upgrade() else {
                            break;
                        };
                        let _ = game.update(cx, |game, cx| {
                            game.tick();
                            cx.notify();
                        });
                    }
                })
                .detach();
            }

            cx.on_action({
                let weak = weak.clone();
                move |_: &TurnUp, cx| update_game(&weak, cx, |g| g.turn(Dir::Up))
            });
            cx.on_action({
                let weak = weak.clone();
                move |_: &TurnDown, cx| update_game(&weak, cx, |g| g.turn(Dir::Down))
            });
            cx.on_action({
                let weak = weak.clone();
                move |_: &TurnLeft, cx| update_game(&weak, cx, |g| g.turn(Dir::Left))
            });
            cx.on_action({
                let weak = weak.clone();
                move |_: &TurnRight, cx| update_game(&weak, cx, |g| g.turn(Dir::Right))
            });
            cx.on_action({
                let weak = weak.clone();
                move |_: &TogglePause, cx| update_game(&weak, cx, |g| g.paused = !g.paused)
            });
            cx.on_action(move |_: &Restart, cx| update_game(&weak, cx, |g| g.restart()));

            cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                        None,
                        size(px(440.0), px(520.0)),
                        cx,
                    ))),
                    ..Default::default()
                },
                move |_, _cx| game,
            )
            .detach_and_log_err(cx);

            cx.activate(true);
        });
}
