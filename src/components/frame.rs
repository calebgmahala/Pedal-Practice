use ratatui::{symbols::border, text::Line, widgets::Block};

pub struct FrameProps<'a> {
    pub title: Line<'a>,
    pub instructions: Line<'a>,
}

pub fn build_frame(props: FrameProps<'_>) -> Block<'_> {
    return Block::bordered()
        .title(props.title.centered())
        .title_bottom(props.instructions.right_aligned())
        .border_set(border::THICK);
}
