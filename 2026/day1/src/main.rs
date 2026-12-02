use std::cmp::Reverse;
use std::collections::HashMap;

fn part1(input: impl AsRef<[u32]>) {
    let mut counts = HashMap::new();
    for id in input.as_ref() {
        *counts.entry(*id).or_insert(0) += 1;
    }
    let mut sorted: Vec<_> = counts.into_iter().collect();
    sorted.sort_by_key(|entry| Reverse(entry.1));

    let result = sorted[0].0 * sorted[1].0 * sorted[2].0;
    assert!(result == 164978112);
    println!("Most common result: {}", result);
}

fn part2(input: impl AsRef<[u32]>) {
    let mut counts = HashMap::new();
    for id in input.as_ref() {
        *counts.entry(*id).or_insert(0) += 1;
    }
    let mut sorted: Vec<_> = counts.into_iter().collect();
    sorted.sort_by_key(|entry| entry.1);

    let result = sorted[0].0 * sorted[1].0 * sorted[2].0;
    assert!(result == 115458408);
    println!("Least common result: {}", result);
}

fn main() {
    let input = include_str!("../input.txt");

    let values = input
        .lines()
        .map(|line| line.parse::<u32>().unwrap())
        .collect::<Vec<_>>();

    part1(&values);
    part2(&values);
}
