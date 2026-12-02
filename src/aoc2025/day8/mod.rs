use itertools::Itertools;

use crate::read;

fn dist_sq((x1, y1, z1): (i32, i32, i32), (x2, y2, z2): (i32, i32, i32)) -> i32 {
    (x1 - x2).pow(2) + (y1 - y2).pow(2) + (z1 - z2).pow(2)
}

pub fn run() {
    let file: Vec<(i32, i32, i32)> = read!()
        .map(|x| {
            x.split(',')
                .map(|c| c.parse().unwrap())
                .collect_tuple()
                .unwrap()
        })
        .collect_vec();

    let mut circuits = vec![];
    let mut junctions = file;
}
