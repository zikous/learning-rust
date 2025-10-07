use crate::maze::Cell;
use std::collections::{HashMap, VecDeque};

pub fn bfs(
    grid: &Vec<Vec<Cell>>,
    start: (usize, usize),
    end: (usize, usize),
) -> Vec<(usize, usize)> {
    let mut queue = VecDeque::new();
    let mut visited = vec![vec![false; grid[0].len()]; grid.len()];
    let mut parent = HashMap::new();

    queue.push_back(start);
    visited[start.1][start.0] = true;

    let directions = [(0, 1), (1, 0), (0, -1), (-1, 0)];

    while let Some((x, y)) = queue.pop_front() {
        if (x, y) == end {
            break;
        }
        for (dx, dy) in directions {
            let nx = x as isize + dx;
            let ny = y as isize + dy;
            if nx >= 0 && ny >= 0 && nx < grid[0].len() as isize && ny < grid.len() as isize {
                let nx = nx as usize;
                let ny = ny as usize;
                if !visited[ny][nx] && matches!(grid[ny][nx], Cell::Path | Cell::End) {
                    visited[ny][nx] = true;
                    parent.insert((nx, ny), (x, y));
                    queue.push_back((nx, ny));
                }
            }
        }
    }

    let mut path = vec![];
    let mut current = end;
    while current != start {
        path.push(current);
        current = parent[&current];
    }
    path.push(start);
    path.reverse();
    path
}
