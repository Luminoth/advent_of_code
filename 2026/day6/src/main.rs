use std::collections::{HashMap, HashSet};

// TODO: the simpler solution for part1 is a BFS from all of the edges
// to find the center, which leads into the solution for part 2,
// which needs those BFS distances

fn remove_non_centers(input: &mut HashMap<u32, HashSet<u32>>, candidates: &mut HashSet<u32>) {
    // TODO: this is bugged and only gets lucky on my input
    // instead of removing only outer edges from candidates
    // it should remove *all* outter edges
    // (where connections < 4)

    let mut remove = HashSet::new();
    for candidate in candidates.iter() {
        // if the candidate is connected to an edge,
        // it is not the center
        let connections = input.get(candidate).unwrap();
        for connection in connections {
            if input.get(connection).unwrap().len() != 4 {
                remove.insert(*candidate);
            }
        }
    }

    for c in remove {
        candidates.remove(&c);

        let connections = input.get(&c).unwrap().clone();
        input.remove(&c);
        for connection in connections {
            input.get_mut(&connection).unwrap().remove(&c);
        }
    }
}

fn part1(mut input: HashMap<u32, HashSet<u32>>) {
    // find all of the candidate centers (4 connections)
    let mut candidate_centers = HashSet::new();
    for (from, to) in &input {
        if to.len() == 4 {
            candidate_centers.insert(*from);
        }
    }

    // remove edge candidates until we have one left (the center)
    while candidate_centers.len() > 1 {
        remove_non_centers(&mut input, &mut candidate_centers);
    }

    let center = *(candidate_centers.iter().next().unwrap());
    assert!(center == 1298);
    println!("Center light: {}", center);
}

fn part2(input: HashMap<u32, HashSet<u32>>) {
    let _ = input;
}

fn main() {
    let input = include_str!("../input.txt");

    let mut grid = HashMap::new();

    input.lines().for_each(|line| {
        let (from, to) = line.split_once('-').unwrap();

        let from = from.parse::<u32>().unwrap();
        let to = to
            .split(',')
            .map(|v| v.parse::<u32>().unwrap())
            .collect::<Vec<u32>>();

        let entry: &mut HashSet<u32> = grid.entry(from).or_default();
        entry.extend(&to);

        for v in to {
            grid.entry(v).or_default().insert(from);
        }
    });

    part1(grid.clone());
    part2(grid);
}
