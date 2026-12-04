use itertools::Itertools;

use crate::{in_grid_bounds, read};

pub fn run() {
    let points = read!().map(|x| x.chars().collect_vec()).collect_vec();

    let mut part1 = 0;
    let height = points.len();

    // idea: same axis a----b
    // and then find c calculated based on width
    for (y, row) in points.iter().enumerate() {
        for x1 in 0..row.len() {
            for x2 in x1 + 1..row.len() {
                if points[y][x1] != '#' || points[y][x2] != '#' {
                    continue;
                }

                let width = x2 - x1;
                if y + width < height
                    && points[y + width][x1] == '#'
                    && points[y + width][x2] == '#'
                {
                    part1 += 1;
                }
            }
        }
    }

    println!("Part1: {part1}");

    // same "width" idea, just we pick from the sets
    let cands = points
        .iter()
        .enumerate()
        .flat_map(|(y, row)| {
            row.iter().enumerate().filter_map(move |(x, &c)| {
                if c == '#' {
                    Some((y as i32, x as i32))
                } else {
                    None
                }
            })
        })
        .collect_vec();

    // cands should be sorted row major, then col (because of how it's iterated)
    let mut part2 = 0;

    for i in 0..cands.len() {
        for j in i + 1..cands.len() {
            let (ay, ax) = cands[i];
            let (by, bx) = cands[j];
            // so by >= ay
            // and bx <=> ax (no guarantees since new row)
            let rise = by - ay;
            /*
            +a--+
            |...b
            |...|
            c...|
            +--d+
            */

            if ax < bx {
                let run = bx - ax;
                let c @ (cy, cx) = (ay + run, ax - rise);
                let d @ (dy, dx) = (by + run, bx - rise);

                if in_grid_bounds(d, &points)
                    && in_grid_bounds(c, &points)
                    && points[dy as usize][dx as usize] == '#'
                    && points[cy as usize][cx as usize] == '#'
                {
                    part2 += 1;
                }
            }
            /*
            +---A-+
            |.....|
            B.....|
            |.....|
            |.....C
            |.....|
            +-D---+
            this can be reduced to above ^ (B A <=> c a)
            */
        }
    }

    println!("Part2: {part2}");
}
