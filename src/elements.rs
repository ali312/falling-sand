use crate::world::World;
use ratatui::style::Color;

type Position = (usize, usize);

pub enum ElementType {
    Stone,
    Sand,
    Water,
}

pub trait Element {
    fn color(&self) -> Color;

    fn next_position(&self, current_position: Position, world: &World) -> Position;
}

pub struct Stone;
pub struct Sand;
pub struct Water;

impl Element for Stone {
    fn color(&self) -> Color {
        Color::Gray
    }

    fn next_position(&self, current_position: Position, _world: &World) -> Position {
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

        let go_left: bool = rand::random();

        if go_left {
            if x > 0 && world.is_cell_empty(x - 1, y + 1) {
                return (x - 1, y + 1);
            }
        }

        if world.is_cell_empty(x + 1, y + 1) {
            return (x + 1, y + 1);
        }

        current_position
    }
}

impl Element for Water {
    fn color(&self) -> Color {
        Color::LightBlue
    }

    fn next_position(&self, current_position: Position, world: &World) -> Position {
        let (x, y) = current_position;

        if world.is_cell_empty(x, y + 1) {
            return (x, y + 1);
        }

        let go_left: bool = rand::random();

        if go_left {
            if x > 0 && world.is_cell_empty(x - 1, y + 1) {
                return (x - 1, y + 1);
            }

            if x > 0 && world.is_cell_empty(x - 1, y) {
                return (x - 1, y);
            }
        }

        if world.is_cell_empty(x + 1, y + 1) {
            return (x + 1, y + 1);
        }
        if world.is_cell_empty(x + 1, y) {
            return (x + 1, y);
        }

        current_position
    }
}
