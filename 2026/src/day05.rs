use itertools::{Itertools, iproduct};
use std::collections::HashSet;

const INPUT: &str = include_str!("../input/day05.txt");

pub fn part1() -> usize {
    solve_part1(INPUT)
}

pub fn part2() -> usize {
    solve_part2(INPUT)
}

fn solve_part1(input: &str) -> usize {
    let buttons = parse(input);
    iproduct!(&buttons, &buttons, &buttons)
        .map(|(a, b, c)| a.apply(b.apply(c.apply(0))))
        .unique()
        .sum()
}
fn solve_part2(input: &str) -> usize {
    let buttons = parse(input);
    let mut unique_results = HashSet::new();
    let mut inputs = vec![0];
    while !inputs.is_empty() {
        inputs = iproduct!(&buttons, inputs)
            .map(|(button, value)| button.apply(value))
            .filter(|&value| value < 10_000)
            // Only new values (that were never seen before) become inputs for the next round
            .filter(|&value| unique_results.insert(value))
            .collect();
    }
    unique_results.iter().sum()
}

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(usize),
    Multiply(usize),
    Divide(usize),
    Replace(usize, usize),
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, value: usize) -> usize {
        match self {
            Button::Append(digit) => value * 10 + digit,
            Button::Multiply(factor) => value * factor,
            Button::Divide(divisor) => value / divisor,
            Button::Replace(from, to) => value
                .to_string()
                .replace(&from.to_string(), &to.to_string())
                .parse()
                .unwrap(),
            Button::Octal => to_octal(value),
            Button::Backspace => value / 10,
        }
    }
}

fn to_octal(value: usize) -> usize {
    format!("{value:o}").parse().unwrap()
}

impl From<&str> for Button {
    fn from(value: &str) -> Self {
        let to_digit = |c: &char| c.to_digit(10).unwrap() as usize;
        match value
            .trim_matches(['[', ']'])
            .chars()
            .collect::<Vec<_>>()
            .as_slice()
        {
            ['o', 'c', 't'] => Button::Octal,
            ['b', 'k', 's', 'p'] => Button::Backspace,
            [a] => Button::Append(to_digit(a)),
            ['*', a] => Button::Multiply(to_digit(a)),
            ['/', a] => Button::Divide(to_digit(a)),
            [a, '-', '>', b] => Button::Replace(to_digit(a), to_digit(b)),
            _ => panic!("Invalid button: '{}'", value),
        }
    }
}

fn parse(input: &str) -> Vec<Button> {
    input.split_whitespace().map(Button::from).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
[9] [*9] [/2] [1->9] [oct] [bksp]
";

    #[test]
    fn test_part1_example() {
        assert_eq!(4_268, solve_part1(EXAMPLE));
    }

    #[test]
    fn test_part1() {
        assert_eq!(19_953, solve_part1(INPUT));
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(35_332_647, solve_part2(EXAMPLE));
    }

    #[test]
    fn test_part2() {
        assert_eq!(39_567_867, solve_part2(INPUT));
    }
}
