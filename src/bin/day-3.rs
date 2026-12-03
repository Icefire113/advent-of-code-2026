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

    // had to turn to ai to find out what i was doing wrong here, I knew my approach was correct,
    // but i just kept running into issues, turns out that a square size of 3 means its a 4x4 grid
    // that one thing showed up as a issue 2x, once with the square size bounds going from 3..n,
    // I knew i needed a minimum size of 3x3, but forgot about 0 when going from my drawing to code,
    // and again in the `for rot in ...` loop, I knew I had to exclude the top one, was doing drawings
    // of a 3x3 and 4x4, I knew a 3x3 had only 1 valid rotation, and a 4x4 had only 2, so i (incorrectly)
    // assumed the bounds would be 1..(size-1), lower bound makes sense, need to exclude the non-rotated version,
    // but the upper bound made sense to me, a 4x4 grid has a size of 4 right, wrong. Its a square_size of 3.
    // And thats how the same (in concept at least) off by one error was a pita for an hour before i gave up.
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
