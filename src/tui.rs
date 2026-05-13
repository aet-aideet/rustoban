use crossterm::event::{KeyCode, KeyEvent, KeyModifiers, MouseEvent};
use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::widgets::Widget;

use crate::game::Direction::{Down, Left, Right, Up};
use crate::game::Game;
use crate::storage::Storage;
use crate::widgets::{BoardWidget, HeaderWidget};

#[derive(Debug)]
pub struct Tui {
    storage: Storage,
}

impl Tui {
    pub fn new() -> Self {
        let mut game = Game::new();
        game.load_level(0).unwrap(); // TODO: error handling

        Tui {
            storage: Storage { exit: false, game },
        }
    }

    pub fn exit(&self) -> bool {
        self.storage.exit
    }
    /// Handles the tick event of the terminal.
    pub fn handle_tick(&self) {}

    pub fn handle_error(&self) {}

    pub fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Char('q') => self.storage.exit = true,
            KeyCode::Char('c') | KeyCode::Char('C')
                if key_event.modifiers == KeyModifiers::CONTROL =>
            {
                self.storage.exit = true
            }
            KeyCode::Char('r') => self
                .storage
                .game
                .load_level(self.storage.game.level_index())
                .unwrap(),
            KeyCode::Char('s') => self
                .storage
                .game
                .load_level(
                    (self.storage.game.level_index() + 1) % self.storage.game.max_level_index(),
                )
                .unwrap(),
            KeyCode::Char('k') | KeyCode::Up => self.storage.game.move_player(&Up),
            KeyCode::Char('j') | KeyCode::Down => self.storage.game.move_player(&Down),
            KeyCode::Char('h') | KeyCode::Left => self.storage.game.move_player(&Left),
            KeyCode::Char('l') | KeyCode::Right => self.storage.game.move_player(&Right),
            _ => {}
        };
    }

    pub fn handle_mouse_event(&mut self, _mouse_event: MouseEvent) {}

    pub fn handle_resize_event(&mut self, _w: u16, _h: u16) {}

    pub fn draw(&self, frame: &mut Frame) {
        frame.render_widget(self, frame.area());
    }
}

impl Default for Tui {
    fn default() -> Self {
        Self::new()
    }
}

impl Widget for &Tui {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let header = HeaderWidget::new(&self.storage);
        let board = BoardWidget::new(&self.storage);
        let layout = Layout::default()
            .direction(ratatui::layout::Direction::Vertical)
            .constraints(vec![Constraint::Min(4), Constraint::Percentage(90)])
            .split(area);

        header.render(layout[0], buf);
        board.render(layout[1], buf);
    }
}

// #[cfg(test)]
// mod tests {
//     use super::*;
//     use ratatui::{buffer::Buffer, layout::Rect, style::Style};
//
//     #[test]
//     fn test_render() {
//         let tui = Tui::default();
//         let mut buf = Buffer::empty(Rect::new(0, 0, 50, 4));
//
//         tui.render(buf.area, &mut buf);
//
//         let mut expected = Buffer::with_lines(vec![
//             "┏━━━━━━━━━━━━ Ratatui App Blueprint ━━━━━━━━━━━━━┓",
//             "┃                  Hello World!                  ┃",
//             "┃                                                ┃",
//             "┗━━━━━━━━━━━━━━━━━━━ Quit <q> ━━━━━━━━━━━━━━━━━━━┛",
//         ]);
//         let title_style = Style::new().bold();
//         let key_style = Style::new().blue().bold();
//         expected.set_style(Rect::new(13, 0, 23, 1), title_style);
//         expected.set_style(Rect::new(26, 3, 4, 1), key_style);
//
//         assert_eq!(buf, expected);
//     }
// }
