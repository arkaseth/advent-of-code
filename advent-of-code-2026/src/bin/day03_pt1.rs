use std::io::{self, Read};

fn main() -> Result<(), std::io::Error> {
    let mut input = String::new();

    input.clear();

    let bytes_read = io::stdin().read_to_string(&mut input)?;

    if bytes_read == 0 {
        return Ok(());
    }

    // let grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    let grid: Vec<Vec<u8>> = input.lines().map(|line| line.bytes().collect()).collect();

    let mut ctr = 0;
    let mut sz = 1;
    let rows = grid.len();
    let cols = grid[0].len();

    loop {
        if sz >= rows || sz >= cols {
            break;
        }

        for i in 0..(rows-sz) {
            for j in 0..(cols-sz) {
                // println!("grid[{i}][{j}] = {}, grid[{i}][{j_sz}] = {}, grid[{i_sz}][{j}] = {}, grid[{i_sz}][{j_sz}] =  {}",
                // grid[i][j] as char,
                // grid[i][j + sz] as char,
                // grid[i+sz][j] as char,
                // grid[i+sz][j+sz] as char,
                // i_sz = i + sz,
                // j_sz = j + sz);
                if grid[i][j] == b'#' && grid[i][j+sz] == b'#' && grid[i+sz][j] == b'#' && grid[i+sz][j+sz] == b'#' {
                    ctr += 1;
                }
            }            
        }
        sz += 1;
    }
    println!("{ctr}");
    Ok(())
}