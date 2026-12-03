use std::fs;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("./input.txt")?;

    // Get the data into a 2D vector
    let grid: Vec<Vec<char>> = contents
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    let rows = grid.len();
    let cols = grid[0].len();

    let mut total = 0;

    // Iterate over the grid but the last row and col
    // It can't be a square at those edges (unless it wraps around) so these are ignored
    for (r, row) in grid.iter().enumerate().take(rows - 1) {
        for (c, &ch) in row.iter().enumerate().take(cols - 1) {
            if ch == '#' {
                for i in 1..(rows - c) {
                    if row[c + i] == '#' {
                        if i < rows - r {
                            if grid[r + i][c] == '#' && grid[r + i][c + i] == '#' {
                                total += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    println!("Part 1: {total}");

    Ok(())
}
