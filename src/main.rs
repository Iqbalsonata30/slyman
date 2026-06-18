use std::{error::Error, io};

use ratatui::{
    Terminal,
    crossterm::event::{self, Event},
    prelude::CrosstermBackend,
};

use crate::{
    app::{App, AppResult},
    tui::Tui,
};
mod app;
mod components;
mod tui;
mod ui;

fn main() -> AppResult<()> {
    let mut app = App::new();

    let backend = CrosstermBackend::new(io::stderr());
    let terminal = Terminal::new(backend)?;

    let mut tui = Tui::new(terminal);
    tui.init()?;

    while app.is_running {
        tui.draw(&mut app)?;
        if let Event::Key(key) = event::read()? {
            app.handle_key_event(key);
        }
    }
    tui.exit()?;
    Ok(())
}
