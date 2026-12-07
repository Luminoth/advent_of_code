use std::collections::HashMap;

use regex::Regex;

#[derive(Debug, Default, Copy, Clone, PartialEq, Eq, Hash)]
struct Coord {
    x: u32,
    y: u32,
}

impl Coord {
    fn new(x: u32, y: u32) -> Self {
        Coord { x, y }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum Instruction {
    At(u32, u32),
    Distance(i32, i32, String),
    Between(String, String),
}

fn parse_instruction(v: &str) -> (String, Instruction) {
    if v.contains("is at") {
        let re = Regex::new(r"(\w+) is at (\d+),(\d+)").unwrap();
        let caps = re.captures(v).unwrap();
        return (
            caps[1].to_owned(),
            Instruction::At(caps[2].parse().unwrap(), caps[3].parse().unwrap()),
        );
    } else if v.contains("is between") {
        let re = Regex::new(r"(\w+) is between (\w+) and (\w+)").unwrap();
        let caps = re.captures(v).unwrap();
        return (
            caps[1].to_owned(),
            Instruction::Between(caps[2].to_owned(), caps[3].to_owned()),
        );
    } else if v.contains(" is ") {
        let re = Regex::new(r"(\w+) is ([+-]\d+),([+-]\d+) from (\w+)").unwrap();
        let caps = re.captures(v).unwrap();
        return (
            caps[1].to_owned(),
            Instruction::Distance(
                caps[2].parse().unwrap(),
                caps[3].parse().unwrap(),
                caps[4].to_owned(),
            ),
        );
    }

    unreachable!()
}

fn resolve_location(
    location: &str,
    instructions: &HashMap<String, Vec<Instruction>>,
    resolved: &mut HashMap<String, Coord>,
) -> Coord {
    if resolved.contains_key(location) {
        return *resolved.get(location).unwrap();
    }

    // TODO: this loop is unnecessary ? we have multiple instructions for some locations
    // but it really seems like we just need one
    // the loop resolves both but the last one resolved wins and that works for my input ...
    let location_instructions = instructions.get(location).unwrap();
    for instruction in location_instructions {
        match instruction {
            Instruction::Distance(x, y, loc) => {
                let resolved_loc = resolve_location(loc, instructions, resolved);

                let x = resolved_loc.x as i32 + x;
                let y = resolved_loc.y as i32 + y;
                resolved.insert(location.to_owned(), Coord::new(x as u32, y as u32));
            }
            Instruction::Between(a, b) => {
                let resolved_a = resolve_location(a, instructions, resolved);
                let resolved_b = resolve_location(b, instructions, resolved);

                let x = (resolved_b.x + resolved_a.x) / 2;
                let y = (resolved_b.y + resolved_a.y) / 2;
                resolved.insert(location.to_owned(), Coord::new(x, y));
            }
            Instruction::At(_, _) => {}
        }
    }

    *resolved.get(location).unwrap()
}

fn part1(instructions: &HashMap<String, Vec<Instruction>>, resolved: &mut HashMap<String, Coord>) {
    let shovel_coords = resolve_location("SHOVEL", instructions, resolved);

    assert!(shovel_coords.x == 13048 && shovel_coords.y == 18671);
    println!("SHOVEL coords: {},{}", shovel_coords.x, shovel_coords.y);
}

fn part2(_instructions: &HashMap<String, Vec<Instruction>>, _resolved: &HashMap<String, Coord>) {
    // TODO: this is probably "find the corner locations and then where they cross in the middle" or something ...
}

fn main() {
    let input = include_str!("../input.txt");

    let mut instructions = HashMap::new();
    let mut resolved = HashMap::new();
    input.lines().for_each(|line| {
        let (location, instruction) = parse_instruction(line);
        if let Instruction::At(x, y) = instruction {
            resolved.insert(location.clone(), Coord::new(x, y));
        }

        let entry: &mut Vec<Instruction> = instructions.entry(location).or_default();
        entry.push(instruction);
    });

    part1(&instructions, &mut resolved);
    part2(&instructions, &resolved);
}
