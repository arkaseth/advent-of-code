use std::io::{self, Read};

fn main() -> Result<(), std::io::Error> {
    let mut input: String = String::new();

    let mut ans = 0;
    
    io::stdin().read_to_string(&mut input)?;

    for line in input.lines() {
        
        let bytes = line.as_bytes();
        
        let n = bytes.len();

        for k in 1..=n {
            let mut valid = true;

            for start in 0..k {
                let mut i = start;
                let mut expected: Option<u8> = None;

                while i < n {
                    if bytes[i] == b'?' {
                        i += k;
                        continue;
                    }
                    if expected == None {
                        expected = Some(bytes[i]);
                        i += k;
                        continue;
                    }

                    if expected != Some(bytes[i]) {
                        valid = false;
                        break;
                    }
                    i += k;
                }

                if !valid {
                    break;
                }
            }

            if valid {
                ans += k;
                break;
            }
        }
    }

    println!("{ans}");
    Ok(())
}