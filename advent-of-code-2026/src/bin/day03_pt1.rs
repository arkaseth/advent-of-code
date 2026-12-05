use std::io::{self, Read};

fn main() -> Result<(), std::io::Error> {
    let mut input = String::new();

    let bytes_read = io::stdin().read_to_string(&mut input)?;

    if bytes_read == 0 {
        return Ok(());
    }

    // let grid: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();

    let grid: Vec<Vec<u8>> = input.lines().map(|line| line.bytes().collect()).collect();
    
    if grid.is_empty() {
        return Ok(());
    }

    let mut count = 0usize;
    let rows = grid.len();
    let cols = grid[0].len();

    for sz in 1..rows.min(cols) {
        for row in 0..(rows-sz) {
            for col in 0..(cols-sz) {
                // println!("grid[{i}][{j}] = {}, grid[{i}][{j_sz}] = {}, grid[{i_sz}][{j}] = {}, grid[{i_sz}][{j_sz}] =  {}",
                // grid[i][j] as char,
                // grid[i][j + sz] as char,
                // grid[i+sz][j] as char,
                // grid[i+sz][j+sz] as char,
                // i_sz = i + sz,
                // j_sz = j + sz);
                if grid[row][col] == b'#' && grid[row][col+sz] == b'#' && grid[row+sz][col] == b'#' && grid[row+sz][col+sz] == b'#' {
                    count += 1;
                }
            }            
        }
    }

    println!("{count}");
    Ok(())
}