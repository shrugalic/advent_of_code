use itertools::Itertools;
use std::collections::HashMap;

const INPUT: &str = include_str!("../input/day02.txt");
const ORDER: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const LEN: usize = ORDER.len();

pub fn part1() -> usize {
    solve_part1(INPUT)
}

pub fn part2() -> usize {
    solve_part2(INPUT)
}

fn solve_part1(input: &str) -> usize {
    let program = parse(input);
    let mut curr_pos = 0;
    let mut total = 0;
    for next in program {
        let next_pos = index_of(next);
        let distance = distance(curr_pos, &next);
        curr_pos = next_pos;
        total += distance;
    }
    total
}

fn solve_part2(input: &str) -> usize {
    let program = parse(input);
    let mut count_by_target: HashMap<char, usize> = program.into_iter().counts();
    let mut curr = 'r';
    let mut total = 0;
    loop {
        let curr_pos = index_of(curr);
        if let Some((next, distance)) = count_by_target
            .iter()
            .filter(|(_, count)| count > &&0)
            .map(|(target, _)| (target, distance(curr_pos, target)))
            .max_by_key(|(_, distance)| *distance)
        {
            curr = *next;
            *count_by_target.get_mut(&curr).unwrap() -= 1;
            total += distance;
        } else {
            return total;
        }
    }
}

fn index_of(next: char) -> usize {
    ORDER.iter().position(|&c| c == next).unwrap()
}

fn distance(pos: usize, next: &char) -> usize {
    let next_pos = ORDER.iter().position(|c| c == next).unwrap();
    if next_pos == pos {
        LEN
    } else {
        (next_pos + LEN - pos) % LEN
    }
}

fn parse(input: &str) -> Vec<char> {
    input.trim().chars().collect()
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
