use std::collections::HashMap;

use itertools::Itertools;

use crate::read;

pub fn run() {
    let file = read!().collect_vec();

    // instead of number -> count, do count -> number
    let mut counts: HashMap<&str, i32> = HashMap::new();

    for line in &file {
        *counts.entry(line).or_default() += 1;
    }

    let mut buckets = vec![vec![]; file.len()];

    for (id, count) in counts {
        buckets[count as usize].push(id.parse::<i32>().unwrap());
    }

    let mut part1 = 1;
    let mut part1_i = 0;

    for b in buckets.iter().rev() {
        for x in b {
            part1 *= x;
            part1_i += 1;
        }
        if part1_i == 3 {
            break;
        }
    }

    println!("Part1: {part1}");

    let mut part2 = 1;
    let mut part2_i = 0;

    for b in buckets.iter() {
        for x in b {
            part2 *= x;
            part2_i += 1;
        }
        if part2_i == 3 {
            break;
        }
    }

    println!("Part2: {part2}");
}
