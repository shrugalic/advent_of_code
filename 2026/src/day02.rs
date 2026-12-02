use itertools::Itertools;
use std::iter::once;

const INPUT: &str = include_str!("../input/day02.txt");
const ORDER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const LEN: usize = ORDER.len();
const START: usize = 0; // 'r'

pub fn part1() -> usize {
    solve_part1(INPUT)
}

pub fn part2() -> usize {
    solve_part2(INPUT)
}

fn solve_part1(input: &str) -> usize {
    once(START)
        .chain(parse(input))
        .tuple_windows()
        .map(|(from, to)| distance(from, to))
        .sum()
}

fn solve_part2(input: &str) -> usize {
    let mut count_by_position = [0; LEN];
    for pos in parse(input) {
        count_by_position[pos] += 1;
    }
    let mut curr = START;
    let mut total = 0;
    while let Some(next) = (0..LEN)
        .filter(|&pos| count_by_position[pos] > 0)
        .max_by_key(|&pos| distance(curr, pos))
    {
        count_by_position[next] -= 1;
        total += distance(curr, next);
        curr = next;
    }
    total
}

fn distance(from: usize, to: usize) -> usize {
    if from == to {
        LEN
    } else {
        (to + LEN - from) % LEN
    }
}

/// Returns the program as a sequence of positions rather than colors
fn parse(input: &str) -> impl Iterator<Item = usize> {
    input
        .trim()
        .chars()
        .map(|c| ORDER.iter().position(|&o| o == c).unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
obbvb
";
    const EXAMPLE2: &str = "\
rybryb
";

    #[test]
    fn test_part1_example() {
        assert_eq!(16, solve_part1(EXAMPLE));
    }

    #[test]
    fn test_part1() {
        assert_eq!(3_895, solve_part1(INPUT));
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(32, solve_part2(EXAMPLE2));
    }

    #[test]
    fn test_part2() {
        assert_eq!(6_337, solve_part2(INPUT));
    }
}
