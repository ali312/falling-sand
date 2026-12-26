mod elements;
mod world;

use crate::elements::{ElementType, Sand, Stone, Water};
use crate::world::World;
use crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, MouseButton, MouseEvent,
    MouseEventKind,
};
use crossterm::execute;
use ratatui::{
    layout::{Constraint, Layout},
    widgets::Paragraph,
};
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
    let mut element_type = ElementType::Sand;
    let mut mouse_event: Option<MouseEvent> = None;

    // Create a stone platform.
    for x in 20..40 {
        world.set(x, 15, Stone);
    }

    loop {
        world.update();

        terminal.draw(|frame| {
            let [header_area, _] =
                Layout::vertical([Constraint::Length(1), Constraint::Min(0)]).areas(frame.area());

            let info = Paragraph::new(format!(
                "Current element: {:?} - [1] Stone  [2] Sand  [3] Water  [q] Quit.",
                element_type
            ));
            frame.render_widget(info, header_area);

            world.render(frame);
        })?;

        if let Some(event) = mouse_event {
            match element_type {
                ElementType::Stone => world.set(event.column.into(), event.row.into(), Stone),
                ElementType::Sand => world.set(event.column.into(), event.row.into(), Sand),
                ElementType::Water => world.set(event.column.into(), event.row.into(), Water),
            }
        }

        if event::poll(Duration::from_millis(50))? {
            match event::read()? {
                Event::Key(key) if key.code == KeyCode::Char('q') => break,
                Event::Key(key) if key.code == KeyCode::Char('1') => {
                    element_type = ElementType::Stone
                }
                Event::Key(key) if key.code == KeyCode::Char('2') => {
                    element_type = ElementType::Sand
                }
                Event::Key(key) if key.code == KeyCode::Char('3') => {
                    element_type = ElementType::Water
                }
                Event::Mouse(event) if event.kind == MouseEventKind::Down(MouseButton::Left) => {
                    mouse_event = Some(event);
                }

                Event::Mouse(event) if event.kind == MouseEventKind::Drag(MouseButton::Left) => {
                    mouse_event = Some(event);
                }

                Event::Mouse(event) if event.kind == MouseEventKind::Up(MouseButton::Left) => {
                    mouse_event = None;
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
