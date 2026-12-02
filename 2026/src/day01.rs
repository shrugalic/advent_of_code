use itertools::Itertools;

const INPUT: &str = include_str!("../input/day01.txt");

pub fn part1() -> u32 {
    solve_part1(INPUT)
}

pub fn part2() -> u32 {
    solve_part2(INPUT)
}

fn solve_part1(input: &str) -> u32 {
    distinct_ids_ascending_by_count(input)
        .iter()
        .rev()
        .take(3)
        .product()
}

fn solve_part2(input: &str) -> u32 {
    distinct_ids_ascending_by_count(input)
        .iter()
        .take(3)
        .product()
}

fn distinct_ids_ascending_by_count(input: &str) -> Vec<u32> {
    parse(input)
        .sorted()
        .dedup_with_count()
        .sorted_by_key(|&(count, _)| count)
        .map(|(_, id)| id)
        .collect()
}

fn parse(input: &str) -> impl Iterator<Item = u32> {
    input.trim().lines().map(|s| s.parse::<u32>().unwrap())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

    #[test]
    fn test_part1_example() {
        assert_eq!(186_276, solve_part1(EXAMPLE));
    }

    #[test]
    fn test_part1() {
        assert_eq!(76_923_790, solve_part1(INPUT));
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(193_050, solve_part2(EXAMPLE));
    }

    #[test]
    fn test_part2() {
        assert_eq!(117_046_800, solve_part2(INPUT));
    }
}
