use std::io::{self, Read};

fn color_index(c: char) -> usize {
    match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!("Invalid colour"),
    }
}

fn main() -> Result<(), std::io::Error> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;

    let mut counts = [0usize; 6];

    for c in input.trim().chars() {
        counts[color_index(c)] += 1;
    }

    let mut curr = 0usize;
    let mut dist = 0usize;
    let mut remaining: usize = counts.iter().sum();

    while remaining > 0 {
        let mut next = curr;

        for step in (1..=6).rev() {
            let candidate = (curr + step) % 6;

            if counts[candidate] > 0 {
                next = candidate;
                break;
            }
        }

        let gap = (next + 6 - curr) % 6;
        let gap = if gap == 0 { 6 } else { gap };

        dist += gap;

        counts[next] -= 1;
        remaining -= 1;

        curr = next;
    }

    println!("{dist}");

    Ok(())
}