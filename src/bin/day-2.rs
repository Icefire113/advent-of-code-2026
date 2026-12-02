use std::{cmp::Ordering, env::args, fs::read_to_string};

use anyhow::Context;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Waypoint {
    pub fn new(b: &u8) -> Option<Self> {
        match b {
            b'r' => Some(Self::Red),
            b'o' => Some(Self::Orange),
            b'y' => Some(Self::Yellow),
            b'g' => Some(Self::Green),
            b'b' => Some(Self::Blue),
            b'v' => Some(Self::Violet),
            _ => None,
        }
    }
}

impl PartialOrd for Waypoint {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Waypoint {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (Self::Red, Self::Red) => Ordering::Equal,
            (Self::Red, _) => Ordering::Less,

            (Self::Orange, Self::Orange) => Ordering::Equal,
            (Self::Orange, _) => Ordering::Greater,

            (Self::Yellow, Self::Yellow) => Ordering::Equal,
            (Self::Yellow, Self::Orange) => Ordering::Less,
            (Self::Yellow, _) => Ordering::Greater,

            (Self::Green, Self::Green) => Ordering::Equal,
            (Self::Green, Self::Yellow | Self::Orange) => Ordering::Less,
            (Self::Green, _) => Ordering::Greater,

            (Self::Blue, Self::Blue) => Ordering::Equal,
            (Self::Blue, Self::Red | Self::Violet) => Ordering::Greater,
            (Self::Blue, _) => Ordering::Less,

            (Self::Violet, Self::Violet) => Ordering::Equal,
            (Self::Violet, Self::Red) => Ordering::Greater,
            (Self::Violet, _) => Ordering::Less,
        }
    }
}

/*
Important:
For part 2, we need to maximize the distance between each waypoint, so by looking at the values from this,
we can build an ordering between them that will maximize the dist, which gives us: the ordering: RVBGYO
*/
fn dist_between(from: &Waypoint, to: &Waypoint) -> u8 {
    match (from, to) {
        (Waypoint::Red, Waypoint::Red) => 6,
        (Waypoint::Red, Waypoint::Orange) => 1,
        (Waypoint::Red, Waypoint::Yellow) => 2,
        (Waypoint::Red, Waypoint::Green) => 3,
        (Waypoint::Red, Waypoint::Blue) => 4,
        (Waypoint::Red, Waypoint::Violet) => 5,
        (Waypoint::Orange, Waypoint::Red) => 5,
        (Waypoint::Orange, Waypoint::Orange) => 6,
        (Waypoint::Orange, Waypoint::Yellow) => 1,
        (Waypoint::Orange, Waypoint::Green) => 2,
        (Waypoint::Orange, Waypoint::Blue) => 3,
        (Waypoint::Orange, Waypoint::Violet) => 4,
        (Waypoint::Yellow, Waypoint::Red) => 4,
        (Waypoint::Yellow, Waypoint::Orange) => 5,
        (Waypoint::Yellow, Waypoint::Yellow) => 6,
        (Waypoint::Yellow, Waypoint::Green) => 1,
        (Waypoint::Yellow, Waypoint::Blue) => 2,
        (Waypoint::Yellow, Waypoint::Violet) => 3,
        (Waypoint::Green, Waypoint::Red) => 3,
        (Waypoint::Green, Waypoint::Orange) => 4,
        (Waypoint::Green, Waypoint::Yellow) => 5,
        (Waypoint::Green, Waypoint::Green) => 6,
        (Waypoint::Green, Waypoint::Blue) => 1,
        (Waypoint::Green, Waypoint::Violet) => 2,
        (Waypoint::Blue, Waypoint::Red) => 2,
        (Waypoint::Blue, Waypoint::Orange) => 3,
        (Waypoint::Blue, Waypoint::Yellow) => 4,
        (Waypoint::Blue, Waypoint::Green) => 5,
        (Waypoint::Blue, Waypoint::Blue) => 6,
        (Waypoint::Blue, Waypoint::Violet) => 1,
        (Waypoint::Violet, Waypoint::Red) => 1,
        (Waypoint::Violet, Waypoint::Orange) => 2,
        (Waypoint::Violet, Waypoint::Yellow) => 3,
        (Waypoint::Violet, Waypoint::Green) => 4,
        (Waypoint::Violet, Waypoint::Blue) => 5,
        (Waypoint::Violet, Waypoint::Violet) => 6,
    }
}

fn main() -> anyhow::Result<()> {
    let prog = read_to_string(args().nth(1).context("Need path to input file")?)?;
    let prog: Vec<Waypoint> = prog
        .trim()
        .bytes()
        .map(|e| Waypoint::new(&e).unwrap())
        .collect();

    let mut cur_wp = Waypoint::Red;
    let mut dist: u64 = 0;
    for instr in &prog {
        dist += dist_between(&cur_wp, instr) as u64;
        cur_wp = *instr;
    }
    println!("Dist original ord: {}", dist);

    let mut new_dist: u64 = 0;
    cur_wp = Waypoint::Red;
    let mut new_prog = prog.clone();
    new_prog.sort();
    for instr in &new_prog {
        new_dist += dist_between(&cur_wp, instr) as u64;
        cur_wp = *instr;
    }
    println!("Dist reord: {}", new_dist);

    Ok(())
}
