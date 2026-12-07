use std::collections::HashSet;

// TODO: a BFS is a better solution for this and makes the second part doable

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
enum Button {
    Number(u32),
    Multiply(u32),
    Divide(u32),
    Replace((u32, u32)),
    Octal,
    Backspace,
}

impl From<&str> for Button {
    fn from(v: &str) -> Button {
        let chs = v.chars().collect::<Vec<_>>();
        if chs[2] == ']' {
            Button::Number(chs[1].to_digit(10).unwrap())
        } else if chs[1] == '*' {
            Button::Multiply(chs[2].to_digit(10).unwrap())
        } else if chs[1] == '/' {
            Button::Divide(chs[2].to_digit(10).unwrap())
        } else if chs[2] == '-' {
            Button::Replace((chs[1].to_digit(10).unwrap(), chs[4].to_digit(10).unwrap()))
        } else if chs[1] == 'o' {
            Button::Octal
        } else if chs[1] == 'b' {
            Button::Backspace
        } else {
            unreachable!();
        }
    }
}

fn to_octal_digits(mut n: u32) -> u32 {
    let mut oct = 0;
    let mut place = 1;
    while n > 0 {
        oct += (n % 8) * place;
        n /= 8;
        place *= 10;
    }
    oct
}

fn replace_digit(mut num: u32, from: u32, to: u32) -> u32 {
    if num == 0 && from == 0 {
        return to;
    }

    let mut result = 0;
    let mut multiplier = 1;

    while num > 0 {
        let mut digit = num % 10;
        if digit == from {
            digit = to;
        }
        result += digit * multiplier;
        multiplier *= 10;
        num /= 10;
    }

    result
}

fn push_button(button: Button, value: u32) -> u32 {
    let result = match button {
        Button::Number(n) => {
            if value == 0 {
                n
            } else {
                (value * 10) + n
            }
        }
        Button::Multiply(n) => value * n,
        Button::Divide(n) => value / n,
        Button::Replace((a, b)) => replace_digit(value, a, b),
        Button::Octal => to_octal_digits(value),
        Button::Backspace => value / 10,
    };

    //println!("{value}: {button:?} = {result}");
    result
}

fn part1(buttons: &Vec<Button>) {
    let mut seen = HashSet::new();

    let mut total = 0;
    for buttoni in buttons {
        let x = push_button(*buttoni, 0);
        if seen.insert(x) {
            total += x;
        }

        for buttonj in buttons {
            let y = push_button(*buttonj, x);
            if seen.insert(y) {
                total += y;
            }

            for buttonk in buttons {
                let z = push_button(*buttonk, y);
                if seen.insert(z) {
                    total += z;
                }
            }
        }
    }

    assert!(total == 14502);
    println!("Total: {total}");
}

fn part2(buttons: &Vec<Button>) {
    let _ = buttons;
}

fn main() {
    let input = include_str!("../input.txt");

    let buttons = input.split_whitespace().map(Button::from).collect();

    part1(&buttons);
    part2(&buttons);
}
