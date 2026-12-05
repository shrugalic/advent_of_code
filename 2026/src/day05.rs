use itertools::Itertools;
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
    buttons
        .iter()
        .cartesian_product(buttons.iter())
        .cartesian_product(buttons.iter())
        .map(|((a, b), c)| a.apply(b.apply(c.apply(0))))
        .unique()
        .sum()
}

fn solve_part2(input: &str) -> usize {
    let buttons = parse(input);
    let mut unique_results: HashSet<usize> = HashSet::new();
    let mut inputs: HashSet<usize> = [0].into_iter().collect();
    while !inputs.is_empty() {
        let results: HashSet<usize> = buttons
            .iter()
            .cartesian_product(inputs.iter())
            .map(|(button, value)| button.apply(*value))
            .filter(|value| *value < 10_000)
            .collect();
        // Only new values (that were never seen before) become inputs for the next round
        inputs = results.difference(&unique_results).copied().collect();
        unique_results.extend(&results);
    }
    unique_results.iter().sum()
}

#[derive(Debug, Clone)]
enum Button {
    Append(u8),
    Multiply(u8),
    Divide(u8),
    Replace(u8, u8),
    Octal,
    Backspace,
}

impl Button {
    fn apply(&self, value: usize) -> usize {
        match self {
            Button::Append(a) => value * 10 + *a as usize,
            Button::Multiply(a) => value * *a as usize,
            Button::Divide(a) => value / *a as usize,
            Button::Replace(a, b) => value
                .to_string()
                .replace(&a.to_string(), &b.to_string())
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
        match value
            .trim_matches(['[', ']'])
            .chars()
            .collect::<Vec<_>>()
            .as_slice()
        {
            ['o', 'c', 't'] => Button::Octal,
            ['b', 'k', 's', 'p'] => Button::Backspace,
            [a] => Button::Append(a.to_digit(10).unwrap() as u8),
            ['*', a] => Button::Multiply(a.to_digit(10).unwrap() as u8),
            ['/', a] => Button::Divide(a.to_digit(10).unwrap() as u8),
            [a, '-', '>', b] => {
                Button::Replace(a.to_digit(10).unwrap() as u8, b.to_digit(10).unwrap() as u8)
            }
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
