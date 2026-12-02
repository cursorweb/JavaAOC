use std::collections::HashMap;

use itertools::Itertools;

use crate::read;

pub fn run() {
    let program = read!(str).chars().collect_vec();

    // roygbv
    // 012345
    let mut waypoint = 0;
    let mut part1 = 0;

    for c in &program {
        let number: i32 = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!(),
        };

        if waypoint == number {
            part1 += 6;
        } else {
            let dist_to_waypoint = (number - waypoint).rem_euclid(6);
            part1 += dist_to_waypoint;
            waypoint = number;
        }
    }

    println!("Part1: {part1}");

    /*
    Greedy part 2: Stack numbers. The longest distance is rr (same color for 6)
    So stacking in roygbv -> rvbgyo is best, because no other rb for example is further.
    */
    let mut counts: HashMap<char, i32> = HashMap::new();
    for c in program {
        *counts.entry(c).or_default() += 1;
    }

    let mut part2 = 0;
    let mut curr_waypoint = 0;
    for c in "rvbgyo".chars() {
        let next_waypoint: i32 = match c {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!(),
        };

        if let Some(num_waypoints) = counts.get(&c) {
            let mut dist_to_next = if next_waypoint == 0 {
                6
            } else {
                (next_waypoint - curr_waypoint).rem_euclid(6)
            };

            // travel to first waypoint, so only travel to remaining waypoints
            dist_to_next += 6 * (num_waypoints - 1);
            part2 += dist_to_next;
            curr_waypoint = next_waypoint;
        }
    }

    println!("Part2: {part2}");
}
