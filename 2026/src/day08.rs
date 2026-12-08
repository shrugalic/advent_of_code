use core::ops::RangeInclusive;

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

#[derive(Debug)]
struct IndexMapping {
    input: RangeInclusive<usize>,
    output: RangeInclusive<usize>,
}
impl IndexMapping {
    fn new(round: usize, seed_len: usize) -> Self {
        Self {
            input: (round - 1)..=(round - 1 + round - 1),
            output: seed_len + sum_of_1_to(round - 1)..=(seed_len + sum_of_1_to(round) - 1),
        }
    }
    fn with_range_including(idx: usize, seed_len: usize) -> Self {
        let mut round = idx.isqrt() / 2; // Conservative estimate, it grows quadratically
        let mut mapping = Self::new(round, seed_len);
        while !mapping.includes_index(idx) {
            round += 1;
            mapping = Self::new(round, seed_len);
        }
        assert!(mapping.includes_index(idx));
        mapping
    }
    /// inclusive
    fn input_end(&self) -> usize {
        *self.input.end()
    }
    fn map_output_to_input(&self, out_idx: usize) -> usize {
        assert!(self.includes_index(out_idx));
        let idx = out_idx - self.output.start();
        self.input_end() - idx // The input order is reversed
    }
    fn includes_index(&self, idx: usize) -> bool {
        self.output.contains(&idx)
    }
}

fn generate_password(seed: &str, start: usize, length: usize) -> String {
    // Each password generation step can be represented as a mapping from output to input index.
    // Starting from the final output indices, map back to the input indices.
    let mut indices: Vec<_> = ((start - 1)..(start - 1 + length)).collect();
    let mut mapping = IndexMapping::with_range_including(indices[0], seed.len());

    // We're done when all indices are within the seed range.
    while indices.iter().any(|&idx| idx >= seed.len()) {
        for idx in indices.iter_mut().filter(|idx| **idx >= seed.len()) {
            if !mapping.includes_index(*idx) {
                mapping = IndexMapping::with_range_including(*idx, seed.len());
            }
            *idx = mapping.map_output_to_input(*idx);
        }
    }

    indices
        .into_iter()
        .map(|idx| seed.chars().nth(idx).unwrap())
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
