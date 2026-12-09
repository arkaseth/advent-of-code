use std::io::{self, Read};
use std::collections::HashSet;

// fn to_octal_i64(mut n: i64) -> i64 {
//     let mut octal = 0;
//     let mut multiplier = 1;

//     while n != 0 {
//         octal += (n % 8) * multiplier;
//         n /= 8;
//         multiplier *= 10;
//     }

//     octal
// }

fn parse_button(token: &str) -> Button {
    match token {
        "[oct]" => Button::ToOctal,
        "[bksp]" => Button::Backspace,
        _ => {
            let int_val;
            
            if token.starts_with("[*") {
                int_val = token
                    .strip_prefix("[*").unwrap()
                    .strip_suffix("]").unwrap();
                Button::Mult(int_val.parse::<i64>().unwrap())
            } else if token.starts_with("[/") {
                int_val = token
                    .strip_prefix("[/").unwrap()
                    .strip_suffix("]").unwrap();
                Button::Div(int_val.parse::<i64>().unwrap())
            } else if token.contains("->") {
                let (from, to) = token
                    .strip_prefix("[").unwrap()
                    .strip_suffix("]").unwrap()
                    .split_once("->").unwrap();
                Button::Replace(from.parse::<u8>().unwrap(), to.parse::<u8>().unwrap())
            } else {
                int_val = token
                    .strip_prefix("[").unwrap()
                    .strip_suffix("]").unwrap();
                Button::Append(int_val.parse::<u8>().unwrap())
            }
        }
    }
}

enum Button {
    Append(u8),
    Mult(i64),
    Div(i64),
    Replace(u8, u8),
    ToOctal,
    Backspace
}

fn apply_button(curr: i64, button: &Button) -> i64 {

    match button {
        Button::Append(digit) => curr * 10 + *digit as i64,

        Button::Mult(digit) => curr * (*digit),

        Button::Div(digit) => curr / (*digit),

        Button::Replace(from, to ) => curr.to_string()
                    .replace(&from.to_string(), &to.to_string())
                    .parse::<i64>().unwrap_or(curr),

        Button::ToOctal =>
            // to_octal_i64(curr);
            format!("{:o}", curr).parse().unwrap_or(curr),

        Button::Backspace => curr / 10,
    }
}

fn explore(curr: i64, buttons: &[Button], valid_nums: &mut HashSet<i64>) { 
    
    if curr > 9999 || valid_nums.contains(&curr) {
        return;
    }

    valid_nums.insert(curr);

    for button in buttons {
        let next = apply_button(curr, button);
        explore(next, buttons, valid_nums);
    }
}

fn main() -> Result<(), std::io::Error> {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input)?;

    let buttons: Vec<Button> = input.split_whitespace().map(parse_button).collect();
    let mut valid_nums: HashSet<i64> = HashSet::new();

    explore(0, &buttons, &mut valid_nums);

    let ans: i64 = valid_nums.iter().sum();

    println!("{ans}");
    
    Ok(())
}