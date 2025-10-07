mod maze;
use maze::display::display;
use maze::solver::bfs;
use maze::{Cell, Maze};

fn main() {
    let width = 42;
    let height = 22;

    let mut maze = Maze::new(width, height);
    let mut visited = vec![vec![false; width]; height];

    maze.generate(1, 1, &mut visited);
    maze.grid[1][1] = Cell::Start;
    maze.grid[height - 2][width - 2] = Cell::End;

    println!("Generated Maze:");
    display(&maze.grid);

    let path = bfs(&maze.grid, (1, 1), (width - 2, height - 2));
    println!("Solution Path Length: {}", path.len());

    for &(x, y) in &path {
        if maze.grid[y][x] == Cell::Path {
            maze.grid[y][x] = Cell::Solution;
        }
    }
    println!("Maze with Path:");
    display(&maze.grid);
}
