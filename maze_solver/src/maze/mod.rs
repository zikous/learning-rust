pub mod display;
pub mod solver;

use rand::{rng, seq::SliceRandom};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Start,
    End,
    Wall,
    Path,
    Solution,
}

pub struct Maze {
    pub width: usize,
    pub height: usize,
    pub grid: Vec<Vec<Cell>>,
}

impl Maze {
    pub fn new(width: usize, height: usize) -> Self {
        let grid = vec![vec![Cell::Wall; width]; height];
        Maze {
            width,
            height,
            grid,
        }
    }

    pub fn generate(&mut self, x: usize, y: usize, visited: &mut Vec<Vec<bool>>) {
        visited[y][x] = true;
        self.grid[y][x] = Cell::Path;

        let mut directions = [(0, -2), (0, 2), (-2, 0), (2, 0)];
        let mut rng = rng();
        directions.shuffle(&mut rng);

        for (dx, dy) in directions {
            let nx = x as isize + dx;
            let ny = y as isize + dy;
            if ny > 0 && ny < self.height as isize && nx > 0 && nx < self.width as isize {
                let nx = nx as usize;
                let ny = ny as usize;
                if !visited[ny][nx] {
                    self.grid[(y + ny) / 2][(x + nx) / 2] = Cell::Path;
                    self.generate(nx, ny, visited);
                }
            }
        }
    }
}
