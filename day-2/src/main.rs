use std::{collections::HashMap, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let values: HashMap<char, i64> =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    let contents = fs::read_to_string("./input.txt")?;
    // Convert the letters into numbers from the Hashmap
    let numbers: Vec<i64> = contents.trim().chars().map(|c| values[&c]).collect();
    println!("Part 1: {:?}", count(&numbers) + numbers[0]);

    // Part 2
    // Sort the number vector from 0, 5, 4, 3, 2, 1
    let mut sorted = numbers.clone();
    sorted.sort_by_key(|&n| std::cmp::Reverse(if n == 0 { 6 } else { n }));

    // Count as same as the last one
    println!("Part 2: {:?}", count(&sorted) + 6);

    Ok(())
}

fn count(numbers: &[i64]) -> i64 {
    // Calculate the differences between the pairs
    // If less than zero then add a 6 to wrap around, else leave alone
    let diffs: Vec<i64> = numbers
        .windows(2)
        .map(|w| {
            let d = w[1] - w[0];
            if d <= 0 { d + 6 } else { d }
        })
        .collect();

    let total: i64 = diffs.iter().sum::<i64>();

    total
}
