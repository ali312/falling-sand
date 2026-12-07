use crate::world::World;
use ratatui::style::Color;

type Position = (usize, usize);

pub trait Element {
    fn color(&self) -> Color;

    fn next_position(&self, current_position: Position, world: &World) -> Position;
}

pub struct Stone;
pub struct Sand;

impl Element for Stone {
    fn color(&self) -> Color {
        Color::Gray
    }

    fn next_position(&self, current_position: Position, world: &World) -> Position {
        current_position
    }
}

impl Element for Sand {
    fn color(&self) -> Color {
        Color::Yellow
    }

    fn next_position(&self, current_position: Position, world: &World) -> Position {
        let (x, y) = current_position;

        if world.is_cell_empty(x, y + 1) {
            return (x, y + 1);
        }

        if x > 0 && world.is_cell_empty(x - 1, y + 1) {
            return (x - 1, y + 1);
        }

        if world.is_cell_empty(x + 1, y + 1) {
            return (x + 1, y + 1);
        }

        current_position
    }
}
