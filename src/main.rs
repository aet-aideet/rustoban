use std::{io::Stdout, time::Duration};

use crossterm::{
    event::{DisableMouseCapture, EnableMouseCapture},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::{Terminal, prelude::CrosstermBackend};

use crate::{events::EventHandler, tui::Tui};

pub mod events;
pub mod game;
pub mod levels;
pub mod storage;
pub mod tui;
pub mod widgets;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let mut tui = Tui::new();
    run(&mut tui).await?;
    Ok(())
}

async fn run(tui: &mut Tui) -> anyhow::Result<()> {
    let mut events = EventHandler::new(Duration::from_millis(250));
    let mut terminal = setup_terminal()?;
    while !tui.exit() {
        //render ui
        terminal.draw(|frame| tui.draw(frame))?;

        //handle events
        match events.next().await? {
            events::Event::Tick => tui.handle_tick(),
            events::Event::Error => tui.handle_error(),
            events::Event::Key(key_event) => tui.handle_key_event(key_event),
            events::Event::Mouse(mouse_event) => tui.handle_mouse_event(mouse_event),
            events::Event::Resize(w, h) => tui.handle_resize_event(w, h),
        }
    }
    restore_terminal(&mut terminal)?;
    Ok(())
}

fn setup_terminal() -> anyhow::Result<Terminal<CrosstermBackend<Stdout>>> {
    let mut stdout = std::io::stdout();

    enable_raw_mode()?;

    execute!(stdout, EnterAlternateScreen, EnableMouseCapture)?;

    Ok(Terminal::new(CrosstermBackend::new(stdout))?)
}

fn restore_terminal(terminal: &mut Terminal<CrosstermBackend<Stdout>>) -> anyhow::Result<()> {
    disable_raw_mode()?;

    execute!(
        terminal.backend_mut(),
        LeaveAlternateScreen,
        DisableMouseCapture
    )?;

    Ok(terminal.show_cursor()?)
}
