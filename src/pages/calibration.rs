use crate::components::frame::{build_frame, FrameProps};
use crate::pages::page::Page;
use crossterm::event::KeyEvent;
use ratatui::{buffer::Buffer, layout::Rect, style::Stylize, text::Line, widgets::Widget};
pub struct Calibration {}

impl Calibration {
    pub fn new() -> Self {
        Self {}
    }
}

impl Page for Calibration {
    fn handle_key_event(&mut self, _key_event: KeyEvent) {
        {}
    }
    fn render(&mut self, area: Rect, buf: &mut Buffer) {
        let frame = build_frame(FrameProps {
            title: " Calibration ".into(),
            instructions: Line::from(vec![" Back ".into(), "<Q> ".blue().bold()]),
        });
        frame.render(area, buf);
    }
}
