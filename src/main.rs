mod elements;
mod world;

use crate::elements::{Sand, Stone};
use crate::world::World;
use crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, MouseButton, MouseEventKind,
};
use crossterm::execute;
use std::io::{self, stdout};
use std::time::Duration;

fn main() {
    let _ = execute!(stdout(), EnableMouseCapture);
    let mut terminal = ratatui::init();
    let _ = run(&mut terminal);
    let _ = execute!(stdout(), DisableMouseCapture);
    ratatui::restore();
}

fn run(terminal: &mut ratatui::DefaultTerminal) -> io::Result<()> {
    let size = terminal.size()?;
    let mut world = World::new(size.width as usize, size.height as usize);
    let mut is_stone = false;

    // Create a stone platform.
    for x in 20..40 {
        world.set(x, 15, Stone);
    }

    loop {
        world.update();

        terminal.draw(|frame| {
            world.render(frame);
        })?;

        if event::poll(Duration::from_millis(50))? {
            match event::read()? {
                Event::Key(key) if key.code == KeyCode::Char('q') => break,
                Event::Key(key) if key.code == KeyCode::Char('1') => is_stone = true,
                Event::Key(key) if key.code == KeyCode::Char('2') => is_stone = false,
                Event::Mouse(event) if event.kind == MouseEventKind::Down(MouseButton::Left) => {
                    if is_stone {
                        world.set(event.column.into(), event.row.into(), Stone);
                    } else {
                        world.set(event.column.into(), event.row.into(), Sand);
                    };
                }
                Event::Resize(width, height) => {
                    world.resize(width as usize, height as usize);
                }
                _ => {}
            }
        }
    }

    Ok(())
}
