use crate::components::{
    method_picker::MethodPicker,
    request_bar::{HttpMethod, RequestBar},
    title_bar::TitleBar,
};
use ratatui::crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use std::error::Error;

pub type AppResult<T> = Result<T, Box<dyn Error>>;

const APP_NAME: &'static str = "S L Y M A N";

enum InputMode {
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
        let example_url = String::from("http://text.xyz");
        Self {
            is_running: true,
            mode: InputMode::NORMAL,
            title_bar: TitleBar { title: APP_NAME },
            request_bar: RequestBar {
                method: HttpMethod::GET,
                method_picker: MethodPicker::new(),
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

    pub fn quit(&mut self) {
        self.is_running = false;
    }

    fn enter_insert_mode(&mut self) {
        self.mode = InputMode::INSERT;
    }
    fn enter_normal_mode(&mut self) {
        self.mode = InputMode::NORMAL;
    }

    pub fn current_mode(&self) -> &'static str {
        self.mode.as_str()
    }

    pub fn handle_key_event(&mut self, key: KeyEvent) {
        match self.mode {
            InputMode::NORMAL => self.handle_normal_mode(key),
            InputMode::INSERT => self.handle_insert_mode(key),
        }
    }

    fn handle_normal_mode(&mut self, key: KeyEvent) {
        match key {
            KeyEvent {
                code: KeyCode::Char('q'),
                ..
            } => self.quit(),
            KeyEvent {
                code: KeyCode::Char('c'),
                modifiers,
                ..
            } if modifiers.contains(KeyModifiers::CONTROL) => self.quit(),
            KeyEvent {
                code: KeyCode::Char('i'),
                ..
            } => self.enter_insert_mode(),
            KeyEvent {
                code: KeyCode::Enter,
                ..
            } => {
                self.request_bar.method = self.request_bar.method_picker.selected_method();
                self.request_bar.method_picker.hide();
            }
            KeyEvent {
                code: KeyCode::Char('m'),
                ..
            } => self.request_bar.method_picker.toggle(),
            KeyEvent {
                code: KeyCode::Up, ..
            } => self.request_bar.method_picker.previous(),
            KeyEvent {
                code: KeyCode::Down,
                ..
            } => self.request_bar.method_picker.next(),
            _ => {}
        }
    }

    fn handle_insert_mode(&mut self, key: KeyEvent) {
        match key {
            KeyEvent {
                code: KeyCode::Esc, ..
            } => self.enter_normal_mode(),
            KeyEvent {
                code: KeyCode::Char('c'),
                modifiers,
                ..
            } if modifiers.contains(KeyModifiers::CONTROL) => self.enter_normal_mode(),
            KeyEvent {
                code: KeyCode::Char(c),
                ..
            } => self.request_bar.insert(c),
            KeyEvent {
                code: KeyCode::Backspace,
                ..
            } => self.request_bar.delete(),
            KeyEvent {
                code: KeyCode::Left,
                ..
            } => self.request_bar.move_left(),
            KeyEvent {
                code: KeyCode::Right,
                ..
            } => self.request_bar.move_right(),

            _ => {}
        }
    }

    fn request(&self) {}
}
