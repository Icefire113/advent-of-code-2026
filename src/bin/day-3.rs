use std::{env::args, fs::read_to_string};

use anyhow::Context;

const TREE: u8 = b'#';

fn main() -> anyhow::Result<()> {
    let input = read_to_string(args().nth(1).context("Need path to input file")?)?;
    let input: Vec<&str> = input.split("\n").map(str::trim).collect::<Vec<_>>();
    let n = input.len();
    let m = input[0].len();
    assert!(n == m);
    let mut squares = 0;

    for square_size in 1..n {
        for sq_start_x in 0..n {
            for sq_start_y in 0..n {
                if sq_start_x + square_size < n && sq_start_y + square_size < n {
                    if input[sq_start_x].as_bytes()[sq_start_y] == TREE
                        && input[sq_start_x + square_size].as_bytes()[sq_start_y] == TREE
                        && input[sq_start_x].as_bytes()[sq_start_y + square_size] == TREE
                        && input[sq_start_x + square_size].as_bytes()[sq_start_y + square_size]
                            == TREE
                    {
                        squares += 1;
                    }
                }
            }
        }
    }

    println!("Normal squares: {}", squares);

    let mut rotated_squares = squares;

    for square_size in 2..n {
        for sq_start_x in 0..n {
            for sq_start_y in 0..n {
                if sq_start_x + square_size < n && sq_start_y + square_size < n {
                    for rot in 1..square_size {
                        if input[sq_start_x + rot].as_bytes()[sq_start_y] == TREE
                            && input[sq_start_x + square_size].as_bytes()[sq_start_y + rot] == TREE
                            && input[sq_start_x + square_size - rot].as_bytes()
                                [sq_start_y + square_size]
                                == TREE
                            && input[sq_start_x].as_bytes()[sq_start_y + square_size - rot] == TREE
                        {
                            rotated_squares += 1
                        }
                    }
                }
            }
        }
    }

    println!("Including rotated squares: {}", rotated_squares);

    Ok(())
}
