const INPUT: &str = include_str!("../input/day08.txt");
const ROUND_2_OFFSET: usize = 100_000_000_000_000;

pub fn part1() -> String {
    solve_part1(INPUT)
}

pub fn part2() -> String {
    solve_part2(INPUT)
}

fn solve_part1(input: &str) -> String {
    let (seed, start, length) = parse(input);
    generate_password(seed, start, length)
}

fn solve_part2(input: &str) -> String {
    let (seed, start, length) = parse(input);
    generate_password(seed, start + ROUND_2_OFFSET, length)
}

fn generate_password(seed: &str, start: usize, length: usize) -> String {
    let mut chars: Vec<_> = seed.chars().collect();
    let mut round = 1;
    while chars.len() < start + length {
        let extension: Vec<_> = chars
            .iter()
            .skip(round - 1)
            .take(round)
            .rev()
            .cloned()
            .collect();
        chars.extend(extension);
        round += 1;
    }

    chars.into_iter().skip(start - 1).take(length).collect()
}

fn parse(input: &str) -> (&str, usize, usize) {
    let lines: Vec<_> = input.trim().lines().collect();
    let seed = lines[0].split_once(": ").unwrap().1;
    let start: usize = lines[1].split_once(": ").unwrap().1.parse().unwrap();
    let length: usize = lines[2].split_once(": ").unwrap().1.parse().unwrap();
    (seed, start, length)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
Seed: abcde
Password start: 60
Password length: 8
";

    #[test]
    fn test_part1_example() {
        assert_eq!("dceacbed", solve_part1(EXAMPLE));
    }

    #[test]
    fn test_part1() {
        assert_eq!("ckscvtksgnvtkwks", solve_part1(INPUT));
    }

    #[test]
    fn test_part2_example() {
        assert_eq!("edebcaac", solve_part2(EXAMPLE));
    }

    #[test]
    fn test_part2() {
        assert_eq!("geheim", solve_part2(INPUT));
    }
}
