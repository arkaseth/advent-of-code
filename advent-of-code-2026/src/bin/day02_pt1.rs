// use std::collections::{HashMap};
use std::io::{self};
// use std::ops::Index;

fn main() -> Result<(), std::io::Error> {

    // let mut map_idx  : HashMap<char, i32> = HashMap::new();

    // map_idx.insert('r', 0);
    // map_idx.insert('o', 1);
    // map_idx.insert('y', 2);
    // map_idx.insert('g', 3);
    // map_idx.insert('b', 4);
    // map_idx.insert('v', 5);

    const COLORS : [char; 6]  = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut input = String::new();

    input.clear();

    let bytes_read = io::stdin().read_line(&mut input)?;

    if bytes_read == 0 {
        return Ok(());
    }

    let trimmed = input.trim();

    let mut dist = 0;
    
    let mut curr = 0;

    for i in trimmed.chars() {
        // let pos = map_idx[&i];
        let pos = COLORS.iter().position(|&x| x == i).unwrap();

        // can also use match to do char -> index mapping
        // let pos = match i {
        //     'r' => 0,
        //     'o' => 1,
        //     'y' => 2,
        //     'g' => 3,
        //     'b' => 4,
        //     'v' => 5,
        //     _ => unreachable!(),
        // };

        if pos == curr {
            dist += 6;
        } else if pos >= curr {
            dist += pos-curr;
        } else {
            dist += 6-curr+pos;
        }
        curr = pos;
    }

    println!("{dist}");

    Ok(())
}