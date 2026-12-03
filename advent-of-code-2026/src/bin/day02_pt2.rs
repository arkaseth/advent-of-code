use std::io::{self};
use std::collections::{HashMap};

fn main() -> Result<(), std::io::Error> {

    let mut input = String::new();

    input.clear();

    let bytes_read = io::stdin().read_line(&mut input)?;

    if bytes_read == 0 {
        return Ok(());
    }

    let trimmed = input.trim();

    let mut dist = 0;
    let mut curr = 'r';

    let mut map : HashMap<char, i32> = HashMap::new();

    for i in trimmed.chars() {
        *map.entry(i).or_insert(0) += 1;
    }

    loop {
        while map.get(&curr).copied().unwrap_or(0) != 0 {
            dist += 6;
            map.entry(curr).and_modify(|entry| *entry -= 1);
        }

        // println!("Sum after same-index iteration on {curr} is {dist}");
        
        let pos = match curr {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!(),
        };

        let mut next_pos = ((pos - 1) % 6 + 6) % 6;
        
        let mut next_char;
        
        loop {
            next_char = match next_pos {
                0 => 'r',
                1 => 'o',
                2 => 'y',
                3 => 'g',
                4 => 'b',
                5 => 'v',
                _ => unreachable!(),
            };

            if next_char == curr {
                break;
            }
            
            if map.get(&next_char).copied().unwrap_or(0) != 0 {
                break;
            }

            next_pos = ((next_pos - 1) % 6 + 6) % 6;
        }

        let gap = (6 + next_pos - pos) % 6;
        dist += gap;
            
        // println!("Curr char: ({curr}, {pos}), Next char: ({next_char}, {next_pos}), gap: {gap}, dist: {dist}");

        curr = next_char;

        if map.get(&curr).copied().unwrap_or(0) == 0 {
            break;
        } else {
            map.entry(curr).and_modify(|entry| *entry -= 1);
        }
    }

    println!("{dist}");

    Ok(())
}