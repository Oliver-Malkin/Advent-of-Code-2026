use std::collections::{HashSet, VecDeque};

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Button {
    Num(usize),
    Mul(usize),
    Div(usize),
    Swap { from: usize, to: usize },
    Oct,
    Bksp,
}

impl Button {
    fn apply(&self, x: usize) -> usize {
        match self {
            Button::Num(n) => x * 10 + n, // Pressing 7 on 12 gives 127
            Button::Mul(n) => x * n,      // Multiply
            Button::Div(n) => x / n,      // Divide
            Button::Swap { from, to } => x // Swap the numbers in x with those in the button
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap_or(x),
            Button::Oct => format!("{x:o}").parse().unwrap_or(x), // Converts to octal as a string, then converts back to integer
            Button::Bksp => x / 10, // divide by 10 removes the last digit 127 becomes 12
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let buttons: Vec<Button> = vec![
        /*Button::Num(9),
        Button::Mul(9),
        Button::Div(2),
        Button::Swap { from: 1, to: 9 },
        Button::Oct,
        Button::Bksp,*/
        Button::Swap { from: 1, to: 9 },
        Button::Mul(7),
        Button::Swap { from: 0, to: 9 },
        Button::Num(3),
        Button::Mul(9),
        Button::Div(2),
        Button::Num(6),
        Button::Oct,
        Button::Bksp,
    ];

    let mut times: HashSet<usize> = HashSet::new(); // All possible time settings

    // Part 1, searching for 1, 2 or 3 button presses
    // 1 button press
    for b in &buttons {
        times.insert(b.apply(0));
    }

    // 2
    for b in &buttons {
        for bu in &buttons {
            times.insert(b.apply(bu.apply(0)));
        }
    }

    // 3
    for b in &buttons {
        for bu in &buttons {
            for but in &buttons {
                times.insert(b.apply(bu.apply(but.apply(0))));
            }
        }
    }

    println!("Part 1: {:?}", times.iter().sum::<usize>());

    // Part 2 - using a BFS
    times.clear(); // Start afresh

    // Next items to be searched
    let mut queue: VecDeque<usize> = VecDeque::new();
    queue.push_back(0); // Starting value is zero

    // Search through the queue until it is empty
    while let Some(value) = queue.pop_front() {
        // Apply each button to the numbers in the queue
        for b in &buttons {
            // Find the next value
            let next_val = b.apply(value);
            // If its inside the range (not bigger than 4 digits) and not seen
            if (0..=9999).contains(&next_val) && times.insert(next_val) {
                // Add new value to the next queue
                queue.push_back(next_val);
            }
        }
    }

    println!("Part 2: {:?}", times.iter().sum::<usize>());

    Ok(())
}
