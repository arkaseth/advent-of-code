
use std::io::{self, Read};

fn main() -> Result<(), std::io::Error> {
    let mut input = String::new();
    let bytes_read = io::stdin().read_to_string(&mut input)?;

    if bytes_read == 0 {
        return Ok(());
    }

    let grid: Vec<Vec<u8>> = input
        .lines()
        .map(|line| line.bytes().collect())
        .collect();

    if grid.is_empty() {
        return Ok(());
    }

    // sparse matrix of (row, col) of '#'
    let mut trees: Vec<(usize, usize)> = Vec::new();

    for (i, row) in grid.iter().enumerate() {
        for (j, &cell) in row.iter().enumerate() {
            if cell == b'#' {
                trees.push((i, j));
            }
        }
    }

    let mut count = 0usize;

    // Any two trees could potentially be opposite corners of a square.
    // By starting the inner loop at i + 1, we avoid checking the same
    // pair twice (and never pair a tree with itself).
    for i in 0..trees.len() {
        for j in (i + 1)..trees.len() {
            let (r1, c1) = trees[i];
            let (r2, c2) = trees[j];

            // Treat this pair as the endpoints of one diagonal.
            let dx = c2 as isize - c1 as isize;
            let dy = r2 as isize - r1 as isize;

            // The other two corners must also have integer coordinates.
            // This is possible only when dx and dy have the same parity
            // (even - even or odd - odd).
            if (dy - dx).rem_euclid(2) != 0 {
                continue;
            }

            // A square has two perpendicular diagonals. We only consider
            // the one with the larger vertical displacement, so that we
            // don't count the same square through both diagonals.
            // When both displacements are equal, dx > 0 breaks the tie.
            if dy.abs() < dx.abs() || (dy.abs() == dx.abs() && dx < 0) {
                continue;
            }

            // Rotate the diagonal by 90 degrees around its midpoint
            // to get the coordinates of the other two corners.
            //
            // These combined expressions avoid losing half-integer
            // midpoint values through integer division.
            let b_r = (r1 as isize + r2 as isize + dx) / 2;
            let b_c = (c1 as isize + c2 as isize - dy) / 2;

            let d_r = (r1 as isize + r2 as isize - dx) / 2;
            let d_c = (c1 as isize + c2 as isize + dy) / 2;

            // Both new corners must lie inside the map and contain trees.
            // Check the bounds first so we don't index outside the grid.
            if b_r < 0 || b_r >= grid.len() as isize ||
                d_r < 0 || d_r >= grid.len() as isize ||
                b_c < 0 || b_c >= grid[0].len() as isize ||
                d_c < 0 || d_c >= grid[0].len() as isize ||
                grid[b_r as usize][b_c as usize] != b'#' ||
                grid[d_r as usize][d_c as usize] != b'#' {
                continue;
            }

            // All four corners contain trees, so we've found a square.
            count += 1;
        }
    }

    println!("{count}");
    Ok(())
}
