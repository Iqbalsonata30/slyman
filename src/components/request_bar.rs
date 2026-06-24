use crate::components::method_picker::MethodPicker;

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
    const METHODS: [HttpMethod; 6] = [
        HttpMethod::GET,
        HttpMethod::POST,
        HttpMethod::PUT,
        HttpMethod::PATCH,
        HttpMethod::DELETE,
        HttpMethod::OPTIONS,
    ];

    pub fn iter() -> impl Iterator<Item = HttpMethod> {
        Self::METHODS.into_iter()
    }

    pub fn as_str(&self) -> &'static str {
        match self {
            Self::GET => "GET",
            Self::POST => "POST",
            Self::PUT => "PUT",
            Self::PATCH => "PATCH",
            Self::DELETE => "DELETE",
            Self::OPTIONS => "OPTIONS",
        }
    }
}

pub struct RequestBar {
    pub method: HttpMethod,
    pub method_picker: MethodPicker,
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
