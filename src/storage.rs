use crate::game::Game;

#[derive(Debug)]
pub struct Storage {
    pub exit: bool,
    pub game: Game,
}
