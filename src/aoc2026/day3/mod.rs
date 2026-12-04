use std::collections::HashSet;

use itertools::Itertools;

use crate::read;

pub fn run() {
    let points = read!()
        .enumerate()
        .flat_map(|(y, row)| {
            row.chars().enumerate().filter_map(move |(x, c)| {
                if c == '#' {
                    Some((y as i32, x as i32))
                } else {
                    None
                }
            })
        })
        .sorted()
        .collect_vec();

    let points_map: HashSet<_> = points.clone().into_iter().collect();

    let mut part1 = 0;
    // brute force:
    for i in 0..points.len() {
        for j in 0..points.len() {
            if i == j {
                continue;
            }
            /*
            a   c
            d   b
            */
            let (ay, ax) = points[i];
            let (by, bx) = points[j];

            let c = (ay, bx);
            let d = (by, ax);

            if points_map.contains(&c)
                && points_map.contains(&d)
                && ((by - ay).abs() == (bx - ax).abs())
            {
                part1 += 1;
            }
        }
    }

    println!("Part1: {}", part1 / 4);
}
