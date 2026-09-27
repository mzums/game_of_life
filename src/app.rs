use std::io;
use ratatui::{DefaultTerminal, crossterm::terminal};
use crossterm::event::{self, Event, KeyCode};
use std::time::{Instant, Duration};
use crate::ui;

pub struct App {
    pub exit: bool,
    pub rows: usize,
    pub cols: usize,
    pub grid: Vec<Vec<bool>>,
    pub new_grid: Vec<Vec<bool>>,
    pub start_time: Instant,
    pub timer: Duration,
    pub last_move: Instant,
}

impl App {
    pub fn new() -> Self {
        App {
            exit: false,
            rows: terminal::size().unwrap().1 as usize,
            cols: terminal::size().unwrap().0 as usize / 2,
            grid: vec![vec![false; terminal::size().unwrap().0 as usize / 2]; terminal::size().unwrap().1 as usize],
            new_grid: vec![vec![false; terminal::size().unwrap().0 as usize / 2]; terminal::size().unwrap().1 as usize],
            start_time: Instant::now(),
            timer: Duration::from_secs(0),
            last_move: Instant::now(),
        }
    }

    fn grid_step(&mut self, terminal: &mut DefaultTerminal) {
        for row in 0..self.rows {
            for col in 0..self.cols {
                let mut neighbours = 0;

                for x in -1isize..2 {
                    for y in -1isize..2 {
                        if x == 0 && y == 0 {
                            continue;
                        }
                        let rowy = row as isize + y;
                        let colx = col as isize + x;

                        if rowy < self.rows as isize && rowy >= 0 &&
                            colx < self.cols as isize && colx >= 0 {
                                let rowy2 = rowy as usize;
                                let colx2 = colx as usize;
                                if self.grid[rowy2][colx2] {
                                    neighbours += 1;
                                }
                            }
                        
                    }
                }

                if self.grid[row][col] {
                    if neighbours < 2 || neighbours > 3 {
                        self.new_grid[row][col] = false;
                    } else {
                        self.new_grid[row][col] = true;
                    }
                } else {
                    if neighbours == 3 {
                        self.new_grid[row][col] = true;
                    }
                }
            }
        }
        self.grid = self.new_grid.clone();
    }

    pub fn run(&mut self, terminal: &mut DefaultTerminal) -> io::Result<()> {
        self.grid[self.rows/2][self.cols/2] = true;
        self.grid[self.rows/2+1][self.cols/2+1] = true;
        self.grid[self.rows/2+2][self.cols/2+1] = true;
        self.grid[self.rows/2+2][self.cols/2] = true;
        self.grid[self.rows/2+2][self.cols/2-1] = true;

        while !self.exit {
            self.rows = terminal::size().unwrap().1 as usize;
            self.cols = terminal::size().unwrap().0 as usize / 2;

            self.timer = Instant::now().duration_since(self.start_time);

            terminal.draw(|frame| ui::render_app(frame, self))?;

            if self.last_move.elapsed() >= Duration::from_secs(1) {
                self.grid_step(terminal);
                self.last_move = Instant::now();
            }

            if event::poll(std::time::Duration::from_millis(50))? {
                if let Event::Key(key_event) = event::read()? {
                    if key_event.kind == crossterm::event::KeyEventKind::Press {
                        match key_event.code {
                            KeyCode::Char('q') | KeyCode::Esc => {
                                self.exit = true;
                            }
                            _ => {}
                        }
                    }
                }
            }


        }

        Ok(())
    }
}