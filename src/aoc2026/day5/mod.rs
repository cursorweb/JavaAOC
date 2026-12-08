use std::collections::{HashSet, VecDeque};

use crate::read;

#[derive(Debug, Clone, Copy)]
enum Button<'a> {
    Num(u32),
    Mult(u32),
    Div(u32),
    Replace(&'a str, &'a str),
    Oct,
    Bksp,
}

use itertools::Itertools;
use Button::*;

pub fn run() {
    let btns = read!(str)
        .split(" ")
        .map(|str| {
            let text = &str[1..str.len() - 1];
            if text == "oct" {
                Oct
            } else if text == "bksp" {
                Bksp
            } else if let Ok(n) = text.parse::<u32>() {
                Num(n)
            } else if text.starts_with('*') {
                Mult(text[1..].parse().unwrap())
            } else if text.starts_with('/') {
                Div(text[1..].parse().unwrap())
            } else {
                let (left, right) = text.split_once("->").unwrap();
                Replace(left, right)
            }
        })
        .collect_vec();

    let mut numbers = HashSet::new();

    for i in 0..btns.len() {
        let mut num = "0".to_string();
        match btns[i] {
            Num(x) => num = x.to_string(),
            Mult(_) => {}
            Div(_) => {}
            Replace(a, b) => num = num.replace(a, b),
            Oct => {}
            Bksp => {}
        }
        numbers.insert(num.clone());
        for j in 0..btns.len() {
            let mut num = num.clone();
            update_num(&mut num, btns[j]);
            numbers.insert(num.clone());
            for k in 0..btns.len() {
                let mut num = num.clone();
                update_num(&mut num, btns[k]);
                numbers.insert(num.clone());
            }
        }
    }

    println!(
        "Part1: {}",
        numbers
            .iter()
            .map(|x| x.parse::<i32>().unwrap())
            .sum::<i32>()
    );

    // bfs on directed graph with 9999 vertices, each with 9 edges
    let mut visited = vec![false; 10_000];
    let mut queue = VecDeque::new();
    queue.push_back(0u32);
    loop {
        let Some(num) = queue.pop_front() else { break };
        for btn in &btns {
            let next_num = match btn {
                Num(x) => num * 10 + x,
                Mult(x) => num * x,
                Div(x) => num / x,
                Replace(a, b) => num.to_string().replace(a, *b).parse().unwrap(),
                Oct => format!("{:o}", num).parse().unwrap(),
                Bksp => num / 10,
            };

            if next_num > 9999 || visited[next_num as usize] {
                continue;
            }
            visited[next_num as usize] = true;
            queue.push_back(next_num);
        }
    }

    let part2: usize = visited
        .iter()
        .enumerate()
        .filter_map(|(i, b)| if *b { Some(i) } else { None })
        .sum();

    println!("Part2: {part2}");
}

fn update_num(num: &mut String, btn: Button) {
    match btn {
        Num(x) => {
            if num == "0" {
                *num = x.to_string();
            }
            num.push_str(&x.to_string());
        }
        Mult(x) => *num = (num.parse::<u32>().unwrap() * x).to_string(),
        Div(x) => *num = (num.parse::<u32>().unwrap() / x).to_string(),
        Replace(a, b) => *num = num.replace(a, b),
        Oct => {
            *num = format!("{:o}", num.parse::<u32>().unwrap());
        }
        Bksp => {
            num.pop();
            if num.is_empty() {
                *num = "0".to_string();
            }
        }
    }
}
