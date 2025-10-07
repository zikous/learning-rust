use crate::maze::Cell;

fn cell_char(cell: &Cell) -> char {
    match cell {
        Cell::Wall => '█',
        Cell::Path => ' ',
        Cell::Start => 'S',
        Cell::End => 'E',
        Cell::Solution => '·',
    }
}

pub fn display(grid: &Vec<Vec<Cell>>) {
    let width = grid[0].len();
    println!("┏{}┓", "━".repeat(width));
    for row in grid {
        print!("┃");
        for cell in row {
            print!("{}", cell_char(cell));
        }
        println!("┃");
    }
    println!("┗{}┛", "━".repeat(width));
}
