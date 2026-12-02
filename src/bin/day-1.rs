use std::{collections::HashMap, env::args, fs::read_to_string};

use anyhow::Context;

fn main() -> anyhow::Result<()> {
    let nums: HashMap<u64, usize> =
        read_to_string(args().nth(1).context("Need path to input file")?)?
            .split("\n")
            .map(|line| line.trim().parse().unwrap())
            .fold(HashMap::new(), |mut acc, n| {
                acc.entry(n).and_modify(|n| *n += 1).or_insert(1);
                acc
            });

    let mut nums: Vec<(&u64, &usize)> = nums.iter().collect();
    nums.sort_by(|a, b| a.1.cmp(b.1));
    let biggest_3: &[(&u64, &usize); 3] = nums.last_chunk::<3>().unwrap();
    let smalletst_3: &[(&u64, &usize); 3] = nums.first_chunk::<3>().unwrap();

    println!("{}", biggest_3.iter().map(|x| x.0).product::<u64>());
    println!("{}", smalletst_3.iter().map(|x| x.0).product::<u64>());

    Ok(())
}
