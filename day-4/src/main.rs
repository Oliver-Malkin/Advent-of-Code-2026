use std::{collections::HashSet, fs};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contents = fs::read_to_string("./input.txt")?;

    let bar_codes: Vec<Vec<char>> = contents
        .lines()
        .map(|line| line.chars().collect())
        .collect();

    let long_bar_code: Vec<char> = contents.chars().filter(|ch| !ch.is_whitespace()).collect();

    let mut total = 0;

    for (_i, code) in bar_codes.iter().enumerate() {
        // Get the distinct characters
        let distinct: HashSet<char> = code.iter().copied().filter(|&ch| ch != '?').collect();

        // All ? or one distinct character is a colour
        if distinct.len() <= 1 {
            total += 1;
            continue;
        }

        // More than one character is a colour
        let mut pattern_length = distinct.len();
        let mut current: Vec<char> = Vec::with_capacity(pattern_length);
        loop {
            let result = generate(pattern_length, &mut current, code);
            if result {
                total += pattern_length;
                break;
            } else {
                pattern_length += 1;
            }
        }
    }

    println!("Part 1: {total}");

    total = 0;

    let mut pattern_length = 6;
    let mut current: Vec<char> = Vec::with_capacity(pattern_length);
    loop {
        println!("{pattern_length}");
        let result = generate(pattern_length, &mut current, &long_bar_code);
        if result {
            total += pattern_length;
            break;
        } else {
            pattern_length += 1;
        }
    }

    println!("Part 2: {total}");

    Ok(())
}

fn test_combination(pattern: &[char], code: &[char]) -> bool {
    // Check if a pattern can create a specified bar code
    let pattern_len = pattern.len();

    for (c, &char) in code.iter().enumerate() {
        if char != '?' {
            // Do we actually care about this colour
            if pattern[c % pattern_len] != char {
                return false;
            }
        }
    }

    true
}

// Generate a list of size n trying all varients of colours
// Test if each one matches, if none match return false
fn generate(n: usize, current: &mut Vec<char>, input: &[char]) -> bool {
    let cols = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    if current.len() == n {
        return test_combination(current, input);
    }

    for &c in &cols {
        current.push(c);
        if generate(n, current, input) {
            return true;
        }
        current.pop();
    }

    false
}
