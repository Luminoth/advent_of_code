use regex::Regex;

// NOTE: assumes chars are 1 byte
fn extend_password(buf: &mut String, start: usize, len: usize) {
    let total = buf.len();
    let skip_from_end = total.saturating_sub(start + len);

    let mut append = String::with_capacity(len);
    for ch in buf.chars().rev().skip(skip_from_end).take(len) {
        append.push(ch);
    }
    buf.push_str(&append);
}

// NOTE: this is total brute force, not a real solution
fn part1(seed: &str, start: usize, len: usize) {
    let mut buf = String::with_capacity((start + len) * 2);
    buf.push_str(seed);

    let mut extend_start = 0;
    let mut extend_len = 1;
    loop {
        extend_password(&mut buf, extend_start, extend_len);

        extend_start += 1;
        extend_len += 1;

        if buf.len() >= start + len {
            break;
        }
    }

    let password = &buf[start - 1..start - 1 + len];
    assert_eq!(password, "vhmwnmfnvhmfctvh");
    println!("Password: {password}");
}

fn part2(_seed: &str, _start: usize, _len: usize) {
    // TODO: so the naive thing obviously doesn't work here
    // this is an unrealistic amount of memory to allocate
    // so there's some going to be a pattern in the extensions
    // that we can use to just calculate the end result without allocating anything
    /*let start = start + 100000000000000;

    let mut buf = String::with_capacity((start + len) * 2);
    buf.push_str(seed);

    let mut extend_start = 0;
    let mut extend_len = 1;
    loop {
        extend_password(&mut buf, extend_start, extend_len);

        extend_start += 1;
        extend_len += 1;

        if buf.len() >= start + len {
            break;
        }
    }

    let password = &buf[start - 1..start - 1 + len];
    //assert_eq!(password, "???");
    println!("Password: {password}");*/
}

fn main() {
    let input = include_str!("../input.txt");

    let re = Regex::new(
        r"Seed: (\w+)
Password start: (\d+)
Password length: (\d+)",
    )
    .unwrap();
    let caps = re.captures(input).unwrap();

    let seed = &caps[1];
    let start = caps[2].parse().unwrap();
    let len = caps[3].parse().unwrap();

    part1(seed, start, len);
    part2(seed, start, len);
}
