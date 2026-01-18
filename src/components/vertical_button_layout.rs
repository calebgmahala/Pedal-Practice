use ratatui::layout::{Constraint, Direction, Layout, Rect};
use std::rc::Rc;

pub struct VerticalButtonLayoutProps {
    pub item_count: usize,
    pub top_padding: u16,
    pub item_height: u16,
    pub item_spacing: u16,
}

pub fn build_vertical_button_layout(props: VerticalButtonLayoutProps, area: Rect) -> Rc<[Rect]> {
    Layout::default()
        .direction(Direction::Vertical)
        .constraints({
            let mut constraints = Vec::new();
            constraints.push(Constraint::Length(props.top_padding)); // Top padding
            for i in 0..props.item_count {
                if i > 0 {
                    constraints.push(Constraint::Length(props.item_spacing)); // Spacing between items
                }
                constraints.push(Constraint::Length(props.item_height)); // Item height
            }
            constraints.push(Constraint::Min(0)); // Remainder
            constraints
        })
        .split(area)
}
