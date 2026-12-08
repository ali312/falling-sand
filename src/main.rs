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
    execute!(stdout(), EnableMouseCapture);
    let mut terminal = ratatui::init();

    let result = run(&mut terminal);

    execute!(stdout(), DisableMouseCapture);
    ratatui::restore();
}

fn run(terminal: &mut ratatui::DefaultTerminal) -> io::Result<()> {
    let mut world = World::new(60, 25);

    // Create a stone platform.
    for x in 20..40 {
        world.set(x, 15, Stone);
    }

    loop {
        // if world.is_cell_empty(30, 0) {
        //     world.set(30, 0, Sand);
        // }

        world.update();

        terminal.draw(|frame| {
            world.render(frame);
        })?;

        if event::poll(Duration::from_millis(50))? {
            match event::read()? {
                Event::Key(key) if key.code == KeyCode::Char('q') => break,
                Event::Mouse(event) if event.kind == MouseEventKind::Down(MouseButton::Left) => {
                    world.set(event.column.into(), event.row.into(), Sand);
                }
                _ => {}
            }
        }
    }

    Ok(())
}
