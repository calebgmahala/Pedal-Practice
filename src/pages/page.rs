use crossterm::event::KeyEvent;
use ratatui::{buffer::Buffer, layout::Rect};
pub trait Page {
    fn handle_key_event(&mut self, key_event: KeyEvent);
    fn render(&mut self, area: Rect, buf: &mut Buffer);
}
