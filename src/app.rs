use crate::components::{
    request_bar::{HttpMethod, RequestBar},
    title_bar::TitleBar,
};
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use std::error::Error;
use tui_menu::{MenuItem, MenuState};

const APP_NAME: &str = "S L Y M A N";

pub type AppResult<T> = Result<T, Box<dyn Error>>;

pub enum InputMode {
    NORMAL,
    INSERT,
}

impl InputMode {
    pub fn as_str(&self) -> &'static str {
        match self {
            InputMode::NORMAL => "NORMAL",
            InputMode::INSERT => "INSERT",
        }
    }
}

pub struct Selected {
    title_bar: TitleBar,
    request_bar: RequestBar,
}

pub struct App {
    pub is_running: bool,
    pub mode: InputMode,
    pub title_bar: TitleBar,
    pub request_bar: RequestBar,
}

impl Default for App {
    fn default() -> Self {
        let example_url = String::from("text.xyz");
        Self {
            is_running: true,
            mode: InputMode::NORMAL,
            title_bar: TitleBar { title: APP_NAME },
            request_bar: RequestBar {
                method: HttpMethod::GET,
                show_method_picker: false,
                method_list: MenuState::new(vec![MenuItem::group(
                    HttpMethod::default().as_str(),
                    HttpMethod::iter()
                        .map(|m| MenuItem::item(m.as_str(), m))
                        .collect(),
                )]),
                url: example_url.clone(),
                cursor_position: example_url.len(),
            },
        }
    }
}

impl App {
    pub fn new() -> Self {
        App::default()
    }

    pub fn tick() {}

    pub fn quit(&mut self) {
        self.is_running = false;
    }

    pub fn handle_key_event(&mut self, key: KeyEvent) {
        match self.mode {
            InputMode::NORMAL => self.handle_normal_mode(key),
            InputMode::INSERT => self.handle_insert_mode(key),
        }
    }

    fn handle_normal_mode(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Char('q') => self.quit(),
            KeyCode::Char('i') => self.mode = InputMode::INSERT,
            _ => {}
        }
    }

    fn handle_insert_mode(&mut self, key: KeyEvent) {
        match key.code {
            KeyCode::Esc => {
                self.mode = InputMode::NORMAL;
            }
            KeyCode::Char(c) => {
                self.request_bar.insert(c);
            }
            KeyCode::Backspace => {
                self.request_bar.delete();
            }
            KeyCode::Left => {
                self.request_bar.move_left();
            }
            KeyCode::Right => {
                self.request_bar.move_right();
            }
            _ => {}
        }
    }
}
