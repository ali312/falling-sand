use ratatui::Frame;

use crate::elements::{Element, ElementType, ElementUpdateIntent, Position};

type Cell = Option<Box<dyn Element>>;

pub struct World {
    pub width: usize,
    pub height: usize,
    cells: Vec<Vec<Cell>>,
}

impl World {
    pub fn new(width: usize, height: usize) -> Self {
        Self {
            width,
            height,
            cells: (0..width)
                .map(|_| (0..height).map(|_| None).collect())
                .collect(),
        }
    }

    pub fn resize(&mut self, width: usize, height: usize) {
        self.cells.truncate(width);
        self.cells
            .resize_with(width, || (0..height).map(|_| None).collect());

        for column in &mut self.cells {
            column.truncate(height);
            column.resize_with(height, || None);
        }

        self.width = width;
        self.height = height;
    }

    pub fn element_type_at_position(&self, x: usize, y: usize) -> Option<ElementType> {
        if x < self.width
            && y < self.height
            && let Some(element) = &self.cells[x][y]
        {
            Some(element.element_type())
        } else {
            None
        }
    }

    pub fn set(&mut self, x: usize, y: usize, element: impl Element + 'static) {
        if x >= self.width || y >= self.height {
            return;
        }
        self.cells[x][y] = Some(Box::new(element));
    }

    pub fn update(&mut self) {
        for y in (0..self.height).rev() {
            for x in 0..self.width {
                if let Some(element) = &self.cells[x][y] {
                    let intent = element.update_intent((x, y), self);

                    match intent {
                        ElementUpdateIntent::Idle => continue,
                        ElementUpdateIntent::Move { new_position } => {
                            let (next_x, next_y) = new_position; //element.next_position((x, y), self);
                            self.cells[next_x][next_y] = self.cells[x][y].take();
                        }
                        ElementUpdateIntent::Switch {
                            old_position,
                            new_position,
                        } => {
                            let active_cell = self.cells[old_position.0][old_position.1].take();
                            let affected_cell = self.cells[new_position.0][new_position.1].take();

                            self.cells[new_position.0][new_position.1] = active_cell;
                            self.cells[old_position.0][old_position.1] = affected_cell;
                        }
                    }
                }
            }
        }
    }

    pub fn render(&self, frame: &mut Frame) {
        let area = frame.area();

        let width = self.width.min(area.width as usize);
        let height = self.height.min(area.height as usize);

        let buffer = frame.buffer_mut();

        for y in 0..height {
            for x in 0..width {
                if let Some(element) = &self.cells[x][y] {
                    buffer[(x as u16, y as u16)].set_bg(element.color());
                }
            }
        }
    }
}
