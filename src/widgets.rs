use ratatui::{
    layout::{Constraint, Layout},
    style::Stylize,
    symbols::border,
    text::Line,
    widgets::{Block, Paragraph, Widget},
};

use crate::storage::Storage;

pub struct HeaderWidget<'a> {
    storage: &'a Storage,
}

impl HeaderWidget<'_> {
    pub fn new<'a>(storage: &'a Storage) -> HeaderWidget<'a> {
        HeaderWidget { storage }
    }
}

impl Widget for &HeaderWidget<'_> {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let title = Line::from(" Rustoban ".bold());
        let block = Block::bordered()
            .title(title.centered())
            .border_set(border::THICK);

        let layout = Layout::default()
            .direction(ratatui::layout::Direction::Horizontal)
            .constraints(vec![Constraint::Percentage(50), Constraint::Percentage(50)])
            .split(block.inner(area));

        block.render(area, buf);

        let mut level_text = Vec::new();
        level_text.push(Line::from(vec![
            "Level: ".into(),
            (self.storage.game.level_index() + 1).to_string().into(),
        ]));
        if self.storage.game.finished() {
            level_text.push(Line::from("SOLVED").green());
        }
        Paragraph::new(level_text).centered().render(layout[0], buf);

        let progress_text = vec![
            Line::from(vec![
                "Moves: ".into(),
                self.storage.game.move_count().to_string().into(),
            ]),
            Line::from(vec![
                "Time: ".into(),
                self.storage.game.duration().as_secs().to_string().bold(),
                " seconds".into(),
            ]),
        ];
        Paragraph::new(progress_text)
            .centered()
            .render(layout[1], buf);
    }
}

pub struct BoardWidget<'a> {
    storage: &'a Storage,
}

impl BoardWidget<'_> {
    pub fn new<'a>(storage: &'a Storage) -> BoardWidget<'a> {
        BoardWidget { storage }
    }
}

impl Widget for &BoardWidget<'_> {
    fn render(self, area: ratatui::prelude::Rect, buf: &mut ratatui::prelude::Buffer)
    where
        Self: Sized,
    {
        let block = Block::bordered().border_set(border::THICK);

        let board_string = self.storage.game.to_string();
        let board: Vec<Line<'_>> = board_string.split("\n").map(|s| s.into()).collect();

        Paragraph::new(board)
            .centered()
            .block(block)
            .render(area, buf);
    }
}
