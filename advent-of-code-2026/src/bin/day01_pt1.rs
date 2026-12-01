use std::collections::{HashMap};
use std::io::{self};

fn main() -> Result<(), std::io::Error> {
    let mut map: HashMap<i32, i32> = HashMap::new(); // (key, count)

    let mut input = String::new();

    loop {
        input.clear();

        let bytes_read = io::stdin().read_line(&mut input)?;

        if bytes_read == 0 {
            break;
        }

        let trimmed = input.trim();

        if trimmed == "quit" {
            println!("Exiting...");
            break;
        }

        let inp_int = trimmed.parse::<i32>().unwrap();

        let count = map.entry(inp_int).or_insert(0);
        *count += 1;
    }

    let mut entries: Vec<_> = map.iter().collect();

    entries.sort_by(|a, b| b.1.cmp(a.1));

    let mut mul = 1;
    let rng = if entries.len() > 3 { 3 } else { entries.len() };

    for i in 0..rng {
        mul *= entries[i].0;
    }

    println!("{mul}");
    Ok(())
}
