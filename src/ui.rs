use std::time::{SystemTime, UNIX_EPOCH};

use crate::app::App;
use ratatui::{
    Frame,
    layout::{Alignment, Constraint, Direction, Flex, Layout, Rect},
    style::{Color, Modifier, Style},
    text::{Line, Span},
    widgets::{Block, Borders, Clear, List, ListItem, Padding, Paragraph},
};
use tui_menu::Menu;

const BG: Color = Color::Rgb(10, 12, 16);
const PANEL: Color = Color::Rgb(13, 15, 20);
const PANEL_DARK: Color = Color::Rgb(9, 11, 15);
const INPUT: Color = Color::Rgb(18, 20, 26);
const SELECTED: Color = Color::Rgb(30, 37, 51);
const BORDER: Color = Color::Rgb(42, 45, 53);
const BORDER_BLUE: Color = Color::Rgb(30, 61, 110);
const MUTED: Color = Color::Rgb(92, 96, 112);
const DIM: Color = Color::Rgb(61, 65, 80);
const TEXT: Color = Color::Rgb(200, 204, 212);
const BLUE: Color = Color::Rgb(126, 184, 247);
const GREEN: Color = Color::Rgb(130, 200, 154);
const YELLOW: Color = Color::Rgb(240, 198, 116);
const ORANGE: Color = Color::Rgb(224, 149, 107);
const RED: Color = Color::Rgb(224, 108, 117);

pub fn render(app: &mut App, frame: &mut Frame) {
    let area = frame.area();
    frame.render_widget(Clear, area);
    frame.render_widget(Block::default().style(Style::default().bg(BG)), area);

    let layout = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(1),
        ])
        .split(area);

    title_bar(app, frame, layout[0]);
    mainbar(app, frame, layout[1]);
    status_bar(frame, layout[2]);
}

pub fn mainbar(app: &mut App, frame: &mut Frame, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Length(24), Constraint::Min(0)])
        .split(area);

    sidebar(frame, chunks[0]);
    workspace(app, frame, chunks[1]);
}

pub fn title_bar(app: &App, frame: &mut Frame, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .padding(Padding::horizontal(1))
        .border_style(Style::default().fg(BORDER_BLUE).bg(PANEL))
        .style(Style::default().bg(PANEL));

    let inner = block.inner(area);
    frame.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([Constraint::Min(0), Constraint::Length(34)])
        .flex(Flex::SpaceBetween)
        .split(inner);

    let title = Paragraph::new(Line::from(vec![
        Span::styled("▸ ", Style::default().fg(BLUE).bg(PANEL)),
        Span::styled(
            app.title_bar.title,
            Style::default()
                .fg(BLUE)
                .bg(PANEL)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled(" │ ", Style::default().fg(MUTED).bg(PANEL)),
        Span::styled(app.mode.as_str(), Style::default().fg(YELLOW).bg(PANEL)),
    ]));

    let meta = Paragraph::new(Line::from(vec![
        Span::styled("workspace: personal", Style::default().fg(DIM).bg(PANEL)),
        Span::styled(" │ ", Style::default().fg(MUTED).bg(PANEL)),
        Span::styled(current_wib_date_time(), Style::default().fg(DIM).bg(PANEL)),
    ]))
    .alignment(Alignment::Right);

    frame.render_widget(title, chunks[0]);
    frame.render_widget(meta, chunks[1]);
}

fn sidebar(frame: &mut Frame, area: Rect) {
    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(BORDER).bg(PANEL))
        .style(Style::default().bg(PANEL));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(0),
            Constraint::Length(3),
        ])
        .split(inner);

    let search = Paragraph::new("/ search...")
        .style(Style::default().fg(DIM).bg(INPUT))
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(BORDER).bg(INPUT))
                .style(Style::default().bg(INPUT)),
        );

    let tree = List::new([
        tree_item("▾ ◈ api-v2", BLUE),
        tree_item("  ▾ ◈ auth", MUTED),
        tree_item("    ● login", YELLOW),
        tree_item("    ● refresh", YELLOW),
        tree_item("    ● logout", RED),
        tree_item("  ▾ ◈ users", MUTED),
        ListItem::new("    ● list users").style(
            Style::default()
                .fg(BLUE)
                .bg(SELECTED)
                .add_modifier(Modifier::BOLD),
        ),
        tree_item("    ● get by id", GREEN),
        tree_item("    ● create user", YELLOW),
        tree_item("    ● update user", ORANGE),
        tree_item("  ▸ ◈ products", MUTED),
    ])
    .style(Style::default().bg(PANEL));

    let env = Paragraph::new(Line::from(vec![
        Span::styled("env  ", Style::default().fg(MUTED).bg(PANEL_DARK)),
        Span::styled("● staging", Style::default().fg(GREEN).bg(PANEL_DARK)),
    ]))
    .block(
        Block::default()
            .borders(Borders::TOP)
            .border_style(Style::default().fg(BORDER).bg(PANEL_DARK))
            .style(Style::default().bg(PANEL_DARK)),
    );

    frame.render_widget(search, chunks[0]);
    frame.render_widget(tree, chunks[1]);
    frame.render_widget(env, chunks[2]);
}

fn workspace(app: &mut App, frame: &mut Frame, area: Rect) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(6),
            Constraint::Percentage(44),
            Constraint::Min(8),
        ])
        .split(area);

    request_bar(app, frame, chunks[0]);
    params_editor(frame, chunks[1]);
    response_pane(frame, chunks[2]);
}

fn request_bar(app: &mut App, frame: &mut Frame, area: Rect) {
    let block = panel_block();
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let rows = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(3), Constraint::Min(0)])
        .split(inner);

    let request = Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Length(8),
            Constraint::Min(16),
            Constraint::Length(8),
        ])
        .split(rows[0]);

    let method_block = Paragraph::new("GET")
        .alignment(Alignment::Left)
        .style(
            Style::default()
                .fg(GREEN)
                .bg(Color::Rgb(26, 99, 68))
                .add_modifier(Modifier::BOLD),
        )
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Rgb(42, 69, 112))),
        );

    let url = Paragraph::new(Line::from(vec![Span::styled(
        app.request_bar.url.clone(),
        Style::default().fg(MUTED).bg(INPUT),
    )]))
    .block(
        Block::default()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(BORDER).bg(INPUT))
            .style(Style::default().bg(INPUT)),
    );

    let send = Paragraph::new("SEND")
        .alignment(Alignment::Center)
        .style(
            Style::default()
                .fg(BLUE)
                .bg(Color::Rgb(26, 39, 68))
                .add_modifier(Modifier::BOLD),
        )
        .block(
            Block::default()
                .borders(Borders::ALL)
                .border_style(Style::default().fg(Color::Rgb(42, 69, 112))),
        );

    let tabs = Paragraph::new(Line::from(vec![
        Span::styled("params", Style::default().fg(TEXT).bg(PANEL)),
        Span::styled("   headers", Style::default().fg(MUTED).bg(PANEL)),
        Span::styled("   body", Style::default().fg(MUTED).bg(PANEL)),
        Span::styled("   auth", Style::default().fg(MUTED).bg(PANEL)),
        Span::styled("   scripts", Style::default().fg(MUTED).bg(PANEL)),
    ]));

    frame.render_widget(method_block, request[0]);
    frame.render_widget(url, request[1]);
    frame.render_widget(send, request[2]);
    frame.render_widget(tabs, rows[1]);

    if app.request_bar.show_method_picker {
        let popup = Rect {
            x: request[0].x,
            y: request[0].y + request[0].height,
            width: 10,
            height: 8,
        };

        frame.render_widget(Clear, popup);
        let menu = Menu::new();
        frame.render_stateful_widget(menu, popup, &mut app.request_bar.method_list);
    }
}

fn params_editor(frame: &mut Frame, area: Rect) {
    let block = panel_block();
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let content = Paragraph::new(vec![
        Line::from(vec![
            Span::styled(
                "KEY",
                Style::default()
                    .fg(MUTED)
                    .bg(PANEL)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("                 "),
            Span::styled(
                "VALUE",
                Style::default()
                    .fg(MUTED)
                    .bg(PANEL)
                    .add_modifier(Modifier::BOLD),
            ),
            Span::raw("              "),
            Span::styled(
                "DESC",
                Style::default()
                    .fg(MUTED)
                    .bg(PANEL)
                    .add_modifier(Modifier::BOLD),
            ),
        ]),
        Line::from(""),
        Line::from(vec![
            Span::styled("☑  ", Style::default().fg(GREEN).bg(PANEL)),
            Span::styled("page", Style::default().fg(BLUE).bg(PANEL)),
            Span::raw("                "),
            Span::styled("1", Style::default().fg(TEXT).bg(PANEL)),
            Span::raw("                  "),
            Span::styled("page number", Style::default().fg(MUTED).bg(PANEL)),
        ]),
        Line::from(vec![
            Span::styled("☑  ", Style::default().fg(GREEN).bg(PANEL)),
            Span::styled("limit", Style::default().fg(BLUE).bg(PANEL)),
            Span::raw("               "),
            Span::styled("{{page_size}}", Style::default().fg(YELLOW).bg(PANEL)),
            Span::raw("         "),
            Span::styled("per page", Style::default().fg(MUTED).bg(PANEL)),
        ]),
        Line::from(vec![
            Span::styled("☐  sort", Style::default().fg(DIM).bg(PANEL)),
            Span::raw("               "),
            Span::styled("created_at", Style::default().fg(DIM).bg(PANEL)),
            Span::raw("          "),
            Span::styled("disabled", Style::default().fg(DIM).bg(PANEL)),
        ]),
        Line::from(""),
        Line::from(Span::styled(
            "+ add parameter",
            Style::default().fg(DIM).bg(PANEL),
        )),
    ])
    .style(Style::default().bg(PANEL));

    frame.render_widget(content, inner);
}

fn response_pane(frame: &mut Frame, area: Rect) {
    let block = panel_block();
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([Constraint::Length(2), Constraint::Min(0)])
        .split(inner);

    let meta = Paragraph::new(Line::from(vec![
        Span::styled(
            "200 OK",
            Style::default()
                .fg(GREEN)
                .bg(PANEL_DARK)
                .add_modifier(Modifier::BOLD),
        ),
        Span::styled("  time: ", Style::default().fg(MUTED).bg(PANEL_DARK)),
        Span::styled(
            "142ms",
            Style::default()
                .fg(Color::Rgb(138, 143, 158))
                .bg(PANEL_DARK),
        ),
        Span::styled("  size: ", Style::default().fg(MUTED).bg(PANEL_DARK)),
        Span::styled(
            "2.4 KB",
            Style::default()
                .fg(Color::Rgb(138, 143, 158))
                .bg(PANEL_DARK),
        ),
        Span::styled(
            "            ‹r› raw  ‹p› pretty",
            Style::default().fg(Color::Rgb(42, 69, 112)).bg(PANEL_DARK),
        ),
    ]))
    .block(
        Block::default()
            .borders(Borders::BOTTOM)
            .border_style(Style::default().fg(BORDER))
            .style(Style::default().bg(PANEL_DARK)),
    );

    let body = Paragraph::new(vec![
        Line::from(Span::styled("{", Style::default().fg(TEXT).bg(PANEL))),
        Line::from(vec![
            Span::styled("  \"data\"", Style::default().fg(BLUE).bg(PANEL)),
            Span::styled(": [", Style::default().fg(TEXT).bg(PANEL)),
        ]),
        Line::from(vec![
            Span::styled("    { ", Style::default().fg(TEXT).bg(PANEL)),
            Span::styled("\"id\"", Style::default().fg(BLUE).bg(PANEL)),
            Span::styled(
                ": 1, ",
                Style::default().fg(Color::Rgb(209, 154, 102)).bg(PANEL),
            ),
            Span::styled("\"name\"", Style::default().fg(BLUE).bg(PANEL)),
            Span::styled(": \"Ariadne Voss\"", Style::default().fg(GREEN).bg(PANEL)),
            Span::styled(" }", Style::default().fg(TEXT).bg(PANEL)),
        ]),
        Line::from(Span::styled("    ...", Style::default().fg(TEXT).bg(PANEL))),
        Line::from(Span::styled("  ],", Style::default().fg(TEXT).bg(PANEL))),
        Line::from(vec![
            Span::styled("  \"meta\"", Style::default().fg(BLUE).bg(PANEL)),
            Span::styled(": { ", Style::default().fg(TEXT).bg(PANEL)),
            Span::styled("\"total\"", Style::default().fg(BLUE).bg(PANEL)),
            Span::styled(
                ": 48",
                Style::default().fg(Color::Rgb(209, 154, 102)).bg(PANEL),
            ),
            Span::styled(" }", Style::default().fg(TEXT).bg(PANEL)),
        ]),
        Line::from(Span::styled("}", Style::default().fg(TEXT).bg(PANEL))),
    ])
    .style(Style::default().bg(PANEL));

    frame.render_widget(meta, chunks[0]);
    frame.render_widget(body, chunks[1]);
}

fn status_bar(frame: &mut Frame, area: Rect) {
    let status = Paragraph::new(Line::from(vec![
        Span::styled(
            "‹tab›",
            Style::default().fg(Color::Rgb(42, 69, 112)).bg(PANEL_DARK),
        ),
        Span::styled(" focus  │  ", Style::default().fg(DIM).bg(PANEL_DARK)),
        Span::styled(
            "‹j/k›",
            Style::default().fg(Color::Rgb(42, 69, 112)).bg(PANEL_DARK),
        ),
        Span::styled(" nav  │  ", Style::default().fg(DIM).bg(PANEL_DARK)),
        Span::styled(
            "‹n›",
            Style::default().fg(Color::Rgb(42, 69, 112)).bg(PANEL_DARK),
        ),
        Span::styled(" new  │  ", Style::default().fg(DIM).bg(PANEL_DARK)),
        Span::styled(
            "‹:›",
            Style::default().fg(Color::Rgb(42, 69, 112)).bg(PANEL_DARK),
        ),
        Span::styled(" cmd", Style::default().fg(DIM).bg(PANEL_DARK)),
        Span::styled(
            "       slyman v0.1.0  ratatui + crossterm",
            Style::default().fg(Color::Rgb(42, 69, 112)).bg(PANEL_DARK),
        ),
    ]))
    .style(Style::default().bg(PANEL_DARK));

    frame.render_widget(status, area);
}

fn panel_block() -> Block<'static> {
    Block::default()
        .borders(Borders::ALL)
        .border_style(Style::default().fg(BORDER).bg(PANEL))
        .style(Style::default().bg(PANEL))
}

fn tree_item(text: &'static str, color: Color) -> ListItem<'static> {
    ListItem::new(text).style(Style::default().fg(color).bg(PANEL))
}

fn current_wib_date_time() -> String {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| (duration.as_secs() + 25_200) % 86_400)
        .unwrap_or(0);

    let hours = seconds / 3_600;
    let minutes = (seconds % 3_600) / 60;
    let seconds = seconds % 60;

    format!("{hours:02}:{minutes:02}:{seconds:02} WIB")
}
