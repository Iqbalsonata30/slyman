use crate::components::request_bar::HttpMethod;
use ratatui::widgets::ListState;

pub struct MethodPicker {
    state: ListState,
    visible: bool,
}

impl MethodPicker {
    pub fn new() -> Self {
        let mut method_state = ListState::default();
        method_state.select(Some(HttpMethod::GET as usize));

        Self {
            state: method_state,
            visible: false,
        }
    }

    pub fn show(&mut self) {
        self.visible = true;
    }

    pub fn hide(&mut self) {
        self.visible = false;
    }
    pub fn toggle(&mut self) {
        self.visible = !self.visible;
    }

    pub fn next(&mut self) {
        let count = HttpMethod::iter().count();
        let next = match self.state.selected() {
            Some(i) => (i + 1) % count,
            None => 0,
        };

        self.state.select(Some(next));
    }

    pub fn previous(&mut self) {
        let count = HttpMethod::iter().count();
        let prev = match self.state.selected() {
            Some(0) | None => count - 1,
            Some(i) => i - 1,
        };

        self.state.select(Some(prev))
    }

    pub fn selected_method(&self) -> HttpMethod {
        HttpMethod::iter()
            .nth(self.state.selected().unwrap_or(0))
            .unwrap_or(HttpMethod::GET)
    }

    pub fn state(&mut self) -> &mut ListState {
        &mut self.state
    }

    pub fn is_visible(&self) -> bool {
        self.visible
    }
}
