use std::collections::HashMap;

const WAYPOINTS: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

fn part1(instructions: impl AsRef<[char]>) {
    let mut total = 0; // total distance
    let mut cur = 0; // index of current waypoint color

    for instr in instructions.as_ref() {
        loop {
            cur = (cur + 1) % WAYPOINTS.len();
            total += 1;

            // if we're at teh correct color, we can stop
            if *instr == WAYPOINTS[cur] {
                break;
            }
        }
    }

    assert!(total == 3672);
    println!("Total: {total}");
}

fn part2(mut instructions: Vec<char>) {
    // map colors to indexes, shifted left one
    // (so r is at the end - longest distance - since that's where we start)
    let wp_map: HashMap<_, _> = WAYPOINTS
        .iter()
        .enumerate()
        .map(|(idx, val)| (val, (idx as isize - 1).rem_euclid(WAYPOINTS.len() as isize)))
        .collect();

    instructions.sort_by(|a, b| {
        let ai = wp_map[a];
        let bi = wp_map[b];
        bi.cmp(&ai)
    });

    let mut total = 0; // total distance
    let mut cur = 0; // index of current waypoint color

    for instr in instructions {
        loop {
            cur = (cur + 1) % WAYPOINTS.len();
            total += 1;

            // if we're at teh correct color, we can stop
            if instr == WAYPOINTS[cur] {
                break;
            }
        }
    }

    assert!(total == 5959);
    println!("Total: {total}");
}

fn main() {
    let input = include_str!("../input.txt");

    let instructions = input.trim_ascii().chars().collect::<Vec<_>>();

    part1(&instructions);
    part2(instructions);
}
