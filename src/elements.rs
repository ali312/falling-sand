use crate::world::World;
use ratatui::style::Color;

pub type Position = (usize, usize);

#[derive(Debug, Eq, PartialEq)]
pub enum ElementType {
    Stone,
    Sand,
    Water,
}

pub enum ElementUpdateIntent {
    Move {
        new_position: Position,
    },
    Switch {
        old_position: Position,
        new_position: Position,
    },
    Idle,
}

pub trait Element {
    fn element_type(&self) -> ElementType;

    fn color(&self) -> Color;

    // fn next_position(&self, current_position: Position, world: &World) -> Position;
    fn update_intent(&self, current_position: Position, world: &World) -> ElementUpdateIntent;
}

pub struct Stone;

pub struct Sand;

pub struct Water;

impl Element for Stone {
    fn element_type(&self) -> ElementType {
        ElementType::Stone
    }

    fn color(&self) -> Color {
        Color::Gray
    }

    // fn next_position(&self, current_position: Position, _world: &World) -> Position {
    //     current_position
    // }

    fn update_intent(&self, _: Position, _: &World) -> ElementUpdateIntent {
        ElementUpdateIntent::Idle
    }
}

impl Element for Sand {
    fn element_type(&self) -> ElementType {
        ElementType::Sand
    }

    fn color(&self) -> Color {
        Color::Yellow
    }

    fn update_intent(&self, current_position: Position, world: &World) -> ElementUpdateIntent {
        let (x, y) = current_position;

        let straight_down = Some((x, y + 1));
        let left_diagonal = x.checked_sub(1).map(|lx| (lx, y + 1));
        let right_diagonal = Some((x + 1, y + 1));

        let candidates = if rand::random() {
            [straight_down, left_diagonal, right_diagonal]
        } else {
            [straight_down, right_diagonal, left_diagonal]
        };

        for target in candidates.into_iter().flatten() {
            if target.0 < world.width && target.1 < world.height {
                if let Some(element_type_below) = world.element_type_at_position(target.0, target.1)
                {
                    if element_type_below == ElementType::Water {
                        return ElementUpdateIntent::Switch {
                            old_position: current_position,
                            new_position: target,
                        };
                    }
                } else {
                    return ElementUpdateIntent::Move {
                        new_position: target,
                    };
                }
            }
        }
        ElementUpdateIntent::Idle
    }
}

impl Element for Water {
    fn element_type(&self) -> ElementType {
        ElementType::Water
    }

    fn color(&self) -> Color {
        Color::LightBlue
    }

    fn update_intent(&self, current_position: Position, world: &World) -> ElementUpdateIntent {
        let (x, y) = current_position;

        let straight_down = Some((x, y + 1));
        let left_diagonal = x.checked_sub(1).map(|lx| (lx, y + 1));
        let left_side = x.checked_sub(1).map(|lx| (lx, y));
        let right_diagonal = Some((x + 1, y + 1));
        let right_side = Some((x + 1, y));

        let candidates = if rand::random() {
            [
                straight_down,
                left_diagonal,
                right_diagonal,
                left_side,
                right_side,
            ]
        } else {
            [
                straight_down,
                right_diagonal,
                left_diagonal,
                right_side,
                left_side,
            ]
        };

        for target in candidates.into_iter().flatten() {
            if target.0 < world.width && target.1 < world.height {
                if world.element_type_at_position(target.0, target.1).is_none() {
                    return ElementUpdateIntent::Move {
                        new_position: target,
                    };
                }
            }
        }
        ElementUpdateIntent::Idle
    }
}
