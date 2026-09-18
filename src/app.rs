use std::io;
use ratatui::{DefaultTerminal, crossterm::terminal};
use crossterm::event::{self, Event, KeyCode};
use crate::ui;

pub struct App {
    pub exit: bool,
    pub rows: usize,
    pub cols: usize,
    pub grid: Vec<Vec<bool>>,
}

impl App {
    pub fn new() -> Self {
        App {
            exit: false,
            rows: terminal::size().unwrap().1 as usize,
            cols: terminal::size().unwrap().0 as usize / 2,
            grid: vec![vec![false; terminal::size().unwrap().0 as usize / 2]; terminal::size().unwrap().1 as usize],
        }
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        while !self.exit {
            self.rows = terminal::size().unwrap().1 as usize;
            self.cols = terminal::size().unwrap().0 as usize / 2;
            self.grid = vec![vec![false; self.cols]; self.rows];
            terminal.draw(|frame| ui::render_app(frame, self))?;

            if let Event::Key(key_event) = event::read()? {
                if key_event.kind == crossterm::event::KeyEventKind::Press {
                    match key_event.code {
                        crossterm::event::KeyCode::Char('q') => {
                            self.exit = true;
                        }
                        KeyCode::Esc => {
                            self.exit = true;
                        }
                        _ => {}
                    }
                }
            }
        }

        Ok(())
    }
}