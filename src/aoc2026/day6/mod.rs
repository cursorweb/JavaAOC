use std::collections::{HashMap, HashSet, VecDeque};

use itertools::Itertools;

use crate::read;

pub fn run() {
    let edges = read!()
        .flat_map(|x| {
            let (left, rights) = x.split_once("-").unwrap();
            let rights = rights.split(",").map(|x| x.parse::<i32>().unwrap());
            rights.map(move |right| (left.parse::<i32>().unwrap(), right))
        })
        .collect_vec();

    let mut graph: HashMap<i32, Vec<i32>> = HashMap::new();
    for (u, v) in edges {
        graph.entry(u).or_default().push(v);
        graph.entry(v).or_default().push(u);
    }

    let mut corners = vec![];

    for (v, l) in &graph {
        if corners.len() == 4 {
            break;
        }

        if l.len() == 2 {
            corners.push(*v);
        }
    }

    /*
    o--o--o
    |  |  |
    o--o--o
    |  |  |
    o--o--o
    n = 9
    sqrt(9) = 3
    */
    // perform a bfs to get reachability within sqrt(n) - 1 steps
    // this is because manhattan distance is, width = sqrt(n), width / 2 * 2 = width - 1 (edges)
    let len = graph.len();
    let max_depth = (len as f32).sqrt() as i32 - 1;
    let mut touched = vec![];

    for corner in corners {
        // then set union
        let mut visited = HashSet::new();
        let mut queue = VecDeque::new();
        queue.push_back((0, corner));
        visited.insert(corner);
        loop {
            let Some((depth, v)) = queue.pop_front() else {
                break;
            };

            if depth == max_depth {
                continue;
            }

            for next in &graph[&v] {
                if visited.contains(next) {
                    continue;
                }
                queue.push_back((depth + 1, *next));
                visited.insert(*next);
            }
        }

        touched.push(visited);
    }

    let merged = touched
        .iter()
        .skip(1)
        .fold(touched.first().cloned().unwrap_or_default(), |acc, set| {
            acc.intersection(set).copied().collect()
        });

    debug_assert!(merged.len() == 1);

    println!("Part1: {:?}", merged.iter().next().unwrap());
}
