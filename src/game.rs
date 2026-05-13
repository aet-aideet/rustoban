use std::{
    fmt::Display,
    time::{Duration, Instant},
};

use crate::levels;

const SPACE: u8 = 0;
const WALL: u8 = 1;
const PLAYER: u8 = 2;
const CARGO: u8 = 4;
const CARGO_SPOT: u8 = 8;
const OUTSIDE: u8 = 16;

type Board = Vec<Vec<u8>>;
pub type GameResult<T> = Result<T, GameError>;

#[derive(Debug)]
pub enum GameError {
    InvalidLevelMap { level: usize, message: String },
}
impl Display for GameError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            GameError::InvalidLevelMap { level, message } => {
                write!(f, "Could not load level {level}: {message}")
            }
        }
    }
}
#[derive(Debug, Default)]
struct FieldIndex {
    r: usize,
    c: usize,
}

pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

#[derive(Debug)]
pub struct Game {
    finished: bool,
    level_index: usize,
    levels: &'static [&'static [&'static str]],
    board: Board,
    board_width: usize,
    board_height: usize,
    pos: FieldIndex,
    moves: i32,
    start_time: Instant,
    duration: Option<Duration>,
}

impl Game {
    pub fn max_level_index(&self) -> usize {
        self.levels.len()
    }

    pub fn level_index(&self) -> usize {
        self.level_index
    }

    pub fn move_count(&self) -> i32 {
        self.moves
    }

    pub fn new() -> Self {
        let level_index: usize = 0;

        Game {
            finished: false,
            level_index,
            levels: levels::LEVELS,
            board: vec![vec![]],
            board_width: 0,
            board_height: 0,
            pos: FieldIndex { r: 0, c: 0 },
            moves: 0,
            start_time: Instant::now(),
            duration: None,
        }
    }

    pub fn load_level(&mut self, level_index: usize) -> GameResult<()> {
        let mut pos_opt: Option<FieldIndex> = None;
        let mut board: Board = vec![];
        for (r, row) in self.levels[level_index].iter().enumerate() {
            let mut r_vec = vec![];
            for (c, symbol) in row.chars().enumerate() {
                let field_val = match symbol {
                    '.' => SPACE,
                    '#' => WALL,
                    'A' => PLAYER,
                    '*' => CARGO,
                    'O' => CARGO_SPOT,
                    ' ' => OUTSIDE,
                    '@' => CARGO + CARGO_SPOT,
                    _ => {
                        return Err(GameError::InvalidLevelMap {
                            level: level_index + 1,
                            message: format!("unknown map symbol: '{symbol}'"),
                        });
                    }
                };
                r_vec.push(field_val);
                if field_val & PLAYER > 0 {
                    pos_opt = Some(FieldIndex { r, c });
                }
            }
            board.push(r_vec);
        }
        self.finished = false;
        self.start_time = Instant::now();
        self.duration = None;
        self.level_index = level_index;
        self.board = board;
        self.board_width = self.levels[level_index][0].len();
        self.board_height = self.levels[level_index].len();
        self.pos = match pos_opt {
            Some(pos) => pos,
            None => {
                return Err(GameError::InvalidLevelMap {
                    level: level_index + 1,
                    message: "missing player symbol".to_string(),
                });
            }
        };

        self.moves = 0;
        Ok(())
    }

    pub fn duration(&self) -> Duration {
        self.duration.unwrap_or_else(|| self.start_time.elapsed())
    }

    pub fn finished(&self) -> bool {
        self.finished
    }
    fn solved(&self) -> bool {
        for row in &self.board {
            for f in row {
                if f & CARGO_SPOT > 0 && f & CARGO == 0 {
                    return false;
                }
            }
        }
        true
    }

    pub fn move_player(&mut self, direction: &Direction) {
        let next_pos = if let Some(np) = Game::next_field(
            self.board_width as i32,
            self.board_height as i32,
            &self.pos,
            direction,
        ) {
            np
        } else {
            return;
        };

        let next_field = self.board[next_pos.r][next_pos.c];
        if !(next_field == SPACE || next_field & CARGO > 0 || next_field & CARGO_SPOT > 0) {
            return;
        }
        if next_field & CARGO > 0 {
            let next_next_pos = if let Some(nnp) = Game::next_field(
                self.board_width as i32,
                self.board_height as i32,
                &next_pos,
                direction,
            ) {
                nnp
            } else {
                return;
            };

            let next_next_field = self.board[next_next_pos.r][next_next_pos.c];
            if !(next_next_field == SPACE || next_next_field == SPACE + CARGO_SPOT) {
                return;
            }
            self.board[next_pos.r][next_pos.c] -= CARGO;
            self.board[next_next_pos.r][next_next_pos.c] += CARGO;
        }
        self.board[self.pos.r][self.pos.c] -= PLAYER;
        self.board[next_pos.r][next_pos.c] += PLAYER;
        self.pos = next_pos;
        if !self.finished {
            self.moves += 1;
            if self.solved() {
                self.finished = true;
                self.duration = Some(self.start_time.elapsed());
            }
        }
    }

    fn next_field(
        board_width: i32,
        board_height: i32,
        pos: &FieldIndex,
        direction: &Direction,
    ) -> Option<FieldIndex> {
        let (r, c) = (pos.r as i32, pos.c as i32);
        let (nr, nc) = match direction {
            Direction::Up => (r - 1, c),
            Direction::Down => (r + 1, c),
            Direction::Left => (r, c - 1),
            Direction::Right => (r, c + 1),
        };
        if nr < 0 || nr >= board_height - 1 || nc < 0 || nc >= board_width - 1 {
            None
        } else {
            Some(FieldIndex {
                r: nr as usize,
                c: nc as usize,
            })
        }
    }
}

impl Default for Game {
    fn default() -> Self {
        Self::new()
    }
}

impl Display for Game {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for r in &self.board {
            for c in r {
                let field = match *c {
                    OUTSIDE => ' ',
                    SPACE => '·',
                    WALL => '█',
                    PLAYER => '🯅',
                    CARGO => '*',
                    CARGO_SPOT => '⊙',
                    10 => '🯉',
                    12 => '⊛',
                    _ => '?',
                };
                write!(f, "{field}")?;
            }
            writeln!(f)?;
        }
        Ok(())
    }
}
