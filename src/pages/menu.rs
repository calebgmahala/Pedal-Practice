use crate::components::button::{build_button, ButtonProps};
use crate::components::frame::{build_frame, FrameProps};
use crate::components::vertical_button_layout::{
    build_vertical_button_layout, VerticalButtonLayoutProps,
};
use crate::context::routes::Routes;
use crate::pages::page::Page;
use crossterm::event::{KeyCode, KeyEvent};
use ratatui::{buffer::Buffer, layout::Rect, style::Stylize, text::Line, widgets::Widget};

pub const MENU_OPTIONS: [&str; 3] = ["Settings", "Calibration", "Exit"];
pub const MENU_OPTIONS_ROUTES_MAP: [Routes; 2] = [Routes::Settings, Routes::Calibration];
pub struct Menu {
    pub selected_option_index: usize,
}

impl Menu {
    pub fn new(selected_option_index: Option<usize>) -> Self {
        Self {
            selected_option_index: selected_option_index.unwrap_or(0),
        }
    }

    fn decrement_selected_option_index(&mut self) {
        self.selected_option_index -= 1;
    }

    fn increment_selected_option_index(&mut self) {
        self.selected_option_index += 1;
    }
}

impl Page for Menu {
    fn handle_key_event(&mut self, key_event: KeyEvent) {
        match key_event.code {
            KeyCode::Up => {
                if self.selected_option_index > 0 {
                    self.decrement_selected_option_index();
                }
            }
            KeyCode::Down => {
                if self.selected_option_index < MENU_OPTIONS.len() - 1 {
                    self.increment_selected_option_index();
                }
            }
            _ => {}
        }
    }

    fn render(&mut self, area: Rect, buf: &mut Buffer) {
        let frame = build_frame(FrameProps {
            title: " Menu ".into(),
            instructions: Line::from(vec![" Quit ".into(), "<Q> ".blue().bold()]),
        });

        // Create inner area accounting for frame borders (1 char on each side)
        let inner_area = frame.inner(area);

        // Create a vertical layout for the buttons
        let vertical = build_vertical_button_layout(
            VerticalButtonLayoutProps {
                item_count: MENU_OPTIONS.len(),
                top_padding: 1,
                item_height: 3,
                item_spacing: 1,
            },
            inner_area,
        );

        // Render each option as a button
        for (index, option) in MENU_OPTIONS.iter().enumerate() {
            let is_selected = index == self.selected_option_index;
            // Each button is at vertical[1 + index * 2] (accounting for padding and spacing)
            let button_area = vertical[1 + index * 2];

            let button = build_button(ButtonProps {
                label: option,
                is_selected,
            });

            button.render(button_area, buf);
        }

        // Render the frame around everything
        frame.render(area, buf);
    }
}
