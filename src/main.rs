mod elements;
mod world;

use crate::elements::{Sand, Stone};
use crate::world::World;
use crossterm::event::{self, Event, KeyCode};
use std::io;
use std::time::Duration;

fn main() {
    let mut terminal = ratatui::init();

    let result = run(&mut terminal);

    ratatui::restore();
}

fn run(terminal: &mut ratatui::DefaultTerminal) -> io::Result<()> {
    let mut world = World::new(60, 25);

    // Create a stone platform.
    for x in 20..40 {
        world.set(x, 15, Stone);
    }

    loop {
        if world.is_cell_empty(30, 0) {
            world.set(30, 0, Sand);
        }

        world.update();

        terminal.draw(|frame| {
            world.render(frame);
        })?;

        if event::poll(Duration::from_millis(50))? {
            if let Event::Key(key) = event::read()? {
                if key.code == KeyCode::Char('q') {
                    break;
                }
            }
        }
    }

    Ok(())
}
