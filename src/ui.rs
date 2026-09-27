use ratatui::{Frame, prelude::*, widgets::*};
use crate::app::App;

pub fn render_app(frame: &mut Frame, app: &App) {
    let grid_area = frame.area();

    render_grid(frame, grid_area, app);
}

fn render_grid(frame: &mut Frame, area: Rect, app: &App) {
    let rows = app.rows - 2;
    let cols = app.cols - 1;
    let cell_width = 2;
    let cell_height = 1;
    
    let grid_block = Block::default()
        .borders(Borders::ALL)
        .title(format!("Timer: {}s", app.timer.as_secs()));
    
    let inner_area = grid_block.inner(area);
    frame.render_widget(grid_block, area);
        
    
    for col_idx in 0..cols {
        for row_idx in 0..rows {
            let x = inner_area.x + (col_idx as u16 * cell_width as u16);
            let y = inner_area.y + (row_idx as u16 * cell_height as u16);
            let cell_area = Rect {
                x,
                y,
                width: cell_width as u16,
                height: cell_height as u16,
            };
            
            let cell_color = if app.grid[row_idx as usize][col_idx as usize] {
                Color::Black
            } else if ((x/cell_width) + y) % 2==0 {
                Color::Rgb(255, 255, 255)
            } else {
                Color::Rgb(220, 220, 220)
            };

            let cell = Block::default()
                .style(Style::default().bg(cell_color));
            
            frame.render_widget(cell, cell_area);
        }
    }
}