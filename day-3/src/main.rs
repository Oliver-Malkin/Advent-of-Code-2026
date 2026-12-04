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

    let rows_range = 0..rows;

    let mut total_pt_one = 0;
    let mut total_pt_two = 0;

    // Iterate over the grid but the last row and col
    // It can't be a square at those edges as we're looking for the top left corner, so these are ignored
    for (r, row) in grid.iter().enumerate().take(rows - 1) {
        for (c, &ch) in row.iter().enumerate().take(cols - 1) {
            if ch == '#' {
                // Find the "normal" squares
                for i in 1..(cols - c) {
                    if row[c + i] == '#' && i < rows - r {
                        if grid[r + i][c] == '#' && grid[r + i][c + i] == '#' {
                            total_pt_one += 1;
                        }
                    }
                }

                // Find the rotated squares
                // Iterate over the rows below the left corner
                for i in 1..(rows - r){ // Iterate over rows below
                    for j in 1..(cols - c) { // Iterate over the rest of the row
                        if grid[r + i][c + j] == '#' { // Find all the trees that are below the left corner (second tree)
                                                       // and to the right of it (excludes stright down to prevent double counting)
                            if rows_range.contains(&(r + i + j)) && i <= (c + j) { // Third tree
                                if grid[r + i + j][c + j - i] == '#' { // Is a tree?
                                    if c >= i && rows_range.contains(&(r + j)) { // Fourth tree
                                        if grid[r + j][c - i] == '#' {
                                            total_pt_two +=1;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    println!("Part 1: {total_pt_one}");
    println!("Part 2: {:?}", (total_pt_one + total_pt_two));

    Ok(())
}
