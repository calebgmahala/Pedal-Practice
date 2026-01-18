use std::io;

use crate::context::routes::Routes;
use crate::pages::calibration::Calibration;
use crate::pages::menu::{Menu, MENU_OPTIONS, MENU_OPTIONS_ROUTES_MAP};
use crate::pages::page::Page;
use crate::pages::settings::Settings;
use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::{DefaultTerminal, Frame};
pub struct App {
    pub page: Routes,
    exit: bool,
    menu: Menu,
    settings: Settings,
    calibration: Calibration,
}

impl App {
    pub fn new() -> Self {
        Self {
            page: Routes::Menu,
            exit: false,
            menu: Menu::new(Some(0)),
            settings: Settings::new(),
            calibration: Calibration::new(),
        }
    }
    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            terminal.draw(|frame| self.draw(frame))?;
            self.handle_events()?;
        }
        Ok(())
    }

    fn draw(&mut self, frame: &mut Frame) {
        let area = frame.area();
        let buf = frame.buffer_mut();
        match self.page {
            Routes::Menu => self.menu.render(area, buf),
            Routes::Settings => self.settings.render(area, buf),
            Routes::Calibration => self.calibration.render(area, buf),
        }
    }

    fn handle_events(&mut self) -> io::Result<()> {
        match event::read()? {
            Event::Key(key_event) if key_event.kind == KeyEventKind::Press => {
                // Handle global navigation keys first
                match key_event.code {
                    KeyCode::Char('q') => {
                        self.handle_back_key_navigation();
                        return Ok(());
                    }
                    KeyCode::Enter => {
                        self.handle_enter_key_navigation();
                        return Ok(());
                    }
                    _ => {}
                }

                // Pass the event to the current page
                match self.page {
                    Routes::Menu => self.menu.handle_key_event(key_event),
                    Routes::Settings => self.settings.handle_key_event(key_event),
                    Routes::Calibration => self.calibration.handle_key_event(key_event),
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn handle_back_key_navigation(&mut self) {
        match self.page {
            Routes::Menu => self.exit(),
            Routes::Settings => self.navigate_to(Routes::Menu),
            Routes::Calibration => self.navigate_to(Routes::Menu),
        }
    }

    fn handle_enter_key_navigation(&mut self) {
        match self.page {
            Routes::Menu => {
                if self.menu.selected_option_index == MENU_OPTIONS.len() - 1 {
                    self.exit();
                    return;
                }
                self.navigate_to(MENU_OPTIONS_ROUTES_MAP[self.menu.selected_option_index].clone())
            }
            _ => {}
        }
    }

    fn navigate_to(&mut self, route: Routes) {
        self.page = route;
    }

    fn exit(&mut self) {
        self.exit = true;
    }
}
