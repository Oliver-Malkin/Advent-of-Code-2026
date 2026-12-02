use std::{collections::HashMap, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("./input.txt")?;

    let numbers: Vec<i64> = contents
        .lines()
        .map(|line| line.trim().parse())
        .collect::<Result<_, _>>()?;

    let mut freq: HashMap<i64, usize> = HashMap::new();
    for &n in &numbers {
        *freq.entry(n).or_insert(0) += 1;
    }

    let mut pairs: Vec<(i64, usize)> = freq.into_iter().collect();
    pairs.sort_by(|a, b| b.1.cmp(&a.1));

    let mut total = 1;
    for (value, _count) in pairs.iter().take(3) {
        total = total * value;
    }

    println!("Part 1 is: {total}");

    // Part 2
    total = 1;
    for (value, _count) in pairs.iter().rev().take(3) {
        total = total * value;
    }

    println!("Part 2 is: {total}");

    Ok(())
}
