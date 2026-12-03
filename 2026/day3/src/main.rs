use std::collections::HashSet;

fn part1(forest: &[Vec<char>]) {
    let mut total = 0;

    for (y, row) in forest.iter().enumerate() {
        for (x, col) in row.iter().enumerate() {
            if *col != '#' {
                continue;
            }

            for i in x + 1..row.len() {
                if row[i] == '#' {
                    let d = i - x;

                    let bottom = y + d;
                    if bottom >= forest.len() {
                        break;
                    }

                    if forest[bottom][x] == '#' && forest[bottom][i] == '#' {
                        total += 1;
                    }
                }
            }
        }
    }

    assert!(total == 366);
    println!("Found {total} squares");
}

// I had to look up this algorithm (array of arrays check for non-grid aligned squares) ...
fn part2(forest: &[Vec<char>]) {
    let rows = forest.len();
    let cols = forest[0].len();

    let mut tree_coords = Vec::new();
    for (y, row) in forest.iter().enumerate() {
        for (x, col) in row.iter().enumerate() {
            if *col == '#' {
                tree_coords.push((x, y));
            }
        }
    }

    let mut squares = HashSet::new();

    for (i, a) in tree_coords.iter().enumerate() {
        for b in tree_coords.iter().skip(i + 1) {
            let dy = b.1 as isize - a.1 as isize;
            let dx = b.0 as isize - a.0 as isize;

            // check both 90-degree perpendicular directions
            // (dx, dy) rotated 90 degrees is (-dy, dx) or (dy, -dx)
            for (px, py) in [(-dy, dx), (dy, -dx)] {
                if let (Some(r3), Some(c3), Some(r4), Some(c4)) = (
                    b.1.checked_add_signed(py),
                    b.0.checked_add_signed(px),
                    a.1.checked_add_signed(py),
                    a.0.checked_add_signed(px),
                ) && r3 < rows
                    && c3 < cols
                    && r4 < rows
                    && c4 < cols
                    && forest[r3][c3] == '#'
                    && forest[r4][c4] == '#'
                {
                    let mut square = vec![*a, *b, (c3, r3), (c4, r4)];
                    square.sort();
                    squares.insert(square);
                }
            }
        }
    }

    let total = squares.len();
    assert!(total == 1696);
    println!("Found {total} squares");
}

fn main() {
    let input = include_str!("../input.txt");

    let forest = input
        .lines()
        .map(|line| line.chars().collect())
        .collect::<Vec<Vec<char>>>();

    part1(&forest);
    part2(&forest);
}
