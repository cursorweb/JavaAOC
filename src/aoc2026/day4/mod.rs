use std::collections::HashSet;

use itertools::Itertools;

use crate::read;

pub fn run() {
    let lines = read!().map(|l| l.chars().collect_vec()).collect_vec();

    let mut part1 = 0;
    for chars in lines.iter() {
        // is there a run of length k?
        let len = chars.len();
        let mut min_k = 0;
        for k in 1..=len {
            // check all i + jk for all jk < n are the same
            let mut works = true;
            'kcheck: for i in 0..len {
                let start = chars[i];
                for j in ((i + k)..len).step_by(k) {
                    if start != '?' && chars[j] != '?' && start != chars[j] {
                        // doesn't work
                        works = false;
                        break 'kcheck;
                    }
                }
            }

            // at this point, k is smallest number
            if works {
                min_k = k;
                break;
            }
        }

        part1 += min_k;
    }

    println!("Part1: {part1}");

    let chars = lines.iter().flatten().copied().collect_vec();
    let len = chars.len();

    let mut dont_work = HashSet::new();
    let mut part2 = 0;

    // optimization: if a run of length k doesn't work, all runs of length x st x divides k
    // don't work either
    for k in (1..=len).rev() {
        if dont_work.contains(&k) {
            continue;
        }
        // check all i + jk for all jk < n are the same
        let mut works = true;
        'kcheck: for i in 0..len {
            let start = chars[i];
            for j in ((i + k)..len).step_by(k) {
                if start != '?' && chars[j] != '?' && start != chars[j] {
                    // doesn't work
                    works = false;
                    break 'kcheck;
                }
            }
        }

        if !works {
            let limit = (k as f64).sqrt() as usize;

            for i in 1..=limit {
                if k % i == 0 {
                    dont_work.insert(i);
                    if i != k / i {
                        dont_work.insert(k / i);
                    }
                }
            }
        } else {
            part2 = k;
        }
    }

    println!("Part2: {part2}");
}
