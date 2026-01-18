use ratatui::{
    layout::Alignment,
    style::{Color, Modifier, Style},
    text::Text,
    widgets::{Block, Borders, Paragraph},
};

pub struct ButtonProps<'a> {
    pub label: &'a str,
    pub is_selected: bool,
}

pub fn build_button<'a>(props: ButtonProps<'a>) -> Paragraph<'a> {
    let button_style = if props.is_selected {
        Style::default()
            .fg(Color::Yellow)
            .add_modifier(Modifier::BOLD)
    } else {
        Style::default().fg(Color::White)
    };

    let border_style = if props.is_selected {
        Style::default().fg(Color::Yellow)
    } else {
        Style::default().fg(Color::Gray)
    };

    let block = Block::default()
        .borders(Borders::ALL)
        .border_style(border_style);

    Paragraph::new(Text::from(props.label))
        .style(button_style)
        .alignment(Alignment::Center)
        .block(block)
}
