use ratatui::Frame;
use ratatui::layout::Position;

use crate::elements::Element;

type Cell = Option<Box<dyn Element>>;

pub struct World {
    width: usize,
    height: usize,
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

    pub fn is_cell_empty(&self, x: usize, y: usize) -> bool {
        x < self.width && y < self.height && self.cells[x][y].is_none()
    }

    pub fn set(&mut self, x: usize, y: usize, element: impl Element + 'static) {
        if x >= self.width || y >= self.height {
            return;
        }
        self.cells[x][y] = Some(Box::new(element));
    }

    pub fn update(&mut self) {
        for y in (0..self.height).rev() {
            for x in (0..self.width) {
                if let Some(element) = &self.cells[x][y] {
                    let (next_x, next_y) = element.next_position((x, y), self);
                    self.cells[next_x][next_y] = self.cells[x][y].take();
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
