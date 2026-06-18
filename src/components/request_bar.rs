use tui_menu::MenuState;

#[derive(Debug, Clone, Default, Copy, PartialEq, Eq)]
pub enum HttpMethod {
    #[default]
    GET,
    POST,
    PUT,
    PATCH,
    DELETE,
    OPTIONS,
}
impl HttpMethod {
    pub const ALL: [HttpMethod; 6] = [
        HttpMethod::GET,
        HttpMethod::POST,
        HttpMethod::PUT,
        HttpMethod::PATCH,
        HttpMethod::DELETE,
        HttpMethod::OPTIONS,
    ];

    pub fn iter() -> impl Iterator<Item = HttpMethod> {
        Self::ALL.into_iter()
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            HttpMethod::GET => "GET",
            HttpMethod::POST => "POST",
            HttpMethod::PUT => "PUT",
            HttpMethod::PATCH => "PATCH",
            HttpMethod::DELETE => "DELETE",
            HttpMethod::OPTIONS => "OPTIONS",
        }
    }
}

pub struct RequestBar {
    pub method: HttpMethod,
    pub show_method_picker: bool,
    pub method_list: MenuState<HttpMethod>,
    pub url: String,
    pub cursor_position: usize,
}

impl RequestBar {
    pub fn insert(&mut self, c: char) {
        self.url.insert(self.cursor_position, c);
        self.cursor_position += 1;
    }

    pub fn delete(&mut self) {
        if self.cursor_position > 0 {
            self.cursor_position -= 1;
            self.url.remove(self.cursor_position);
        }
    }

    pub fn move_left(&mut self) {
        self.cursor_position = self.cursor_position.saturating_sub(1);
    }

    pub fn move_right(&mut self) {
        self.cursor_position = (self.cursor_position + 1).min(self.url.len());
    }
}
