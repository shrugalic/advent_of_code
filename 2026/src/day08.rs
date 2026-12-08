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

fn sum_of_1_to(n: usize) -> usize {
    n * (n + 1) / 2
}

/// Each password generation step can be represented as a mapping from output to input index.
/// This maps the final output index all the way back to an input index within the seed range.
fn source_index(idx: usize, seed_len: usize) -> usize {
    // sum is the total number of characters appended by all steps
    let sum = idx - seed_len;
    // Solve the quadratic formula sum_of_1_to(round - 1) <= sum < sum_of_1_to(round) for round
    let round = ((8 * sum + 1).isqrt() - 1) / 2 + 1;
    let offset_in_round = sum - sum_of_1_to(round - 1);
    2 * (round - 1) - offset_in_round
}

fn generate_password(seed: &str, start: usize, length: usize) -> String {
    let seed = seed.as_bytes();
    (start - 1..start - 1 + length)
        .map(|mut idx| {
            while idx >= seed.len() {
                idx = source_index(idx, seed.len());
            }
            seed[idx] as char
        })
        .collect()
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
        assert_eq!("kwcgnvvcsgnvtkwc", solve_part2(INPUT));
    }
}
