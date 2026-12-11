use std::cmp::max;
use std::fmt::Debug;
use std::ops::RangeInclusive;

const INPUT: &str = include_str!("../input/day11.txt");
const NORTH_POLE_ITEM_NUMBER: isize = 2026;

pub fn part1() -> isize {
    solve_part1(INPUT)
}

pub fn part2() -> usize {
    solve_part2(INPUT)
}

fn solve_part1(input: &str) -> isize {
    Software::from(input).apply_to(NORTH_POLE_ITEM_NUMBER)
}

fn solve_part2(input: &str) -> usize {
    Software::from(input)
        .input_options_resulting_in(NORTH_POLE_ITEM_NUMBER)
        .count()
}

struct Software {
    instructions: Vec<Instruction>,
}

struct Instruction {
    operation: Operation,
    condition: Option<Condition>,
}

enum Operation {
    Add(isize),
    SubtractFrom(isize),
}

enum Condition {
    LessThan(isize),
    GreaterThan(isize),
}

#[derive(Default, Debug, PartialEq)]
struct LocationIdRanges {
    ranges: Vec<RangeInclusive<isize>>,
}

impl LocationIdRanges {
    fn from(range: RangeInclusive<isize>) -> LocationIdRanges {
        LocationIdRanges {
            ranges: vec![range],
        }
    }
    fn replace_with(&mut self, mut ranges: Vec<RangeInclusive<isize>>) {
        ranges.retain(|r| !r.is_empty());
        ranges.sort_unstable_by_key(|r| *r.start());

        let mut merged: Vec<RangeInclusive<isize>> = Vec::with_capacity(ranges.len());
        for range in ranges {
            match merged.last_mut() {
                // overlaps or touches the last one → extend it
                Some(last) if *range.start() <= last.end() + 1 => {
                    *last = *last.start()..=*max(last.end(), range.end());
                }
                _ => merged.push(range),
            }
        }
        self.ranges = merged;
    }
    fn count(&self) -> usize {
        self.ranges
            .iter()
            .map(|range| (range.end() - range.start() + 1) as usize)
            .sum()
    }
}

impl Software {
    fn apply_to(&self, initial_value: isize) -> isize {
        self.instructions
            .iter()
            .fold(initial_value, |acc, instruction| {
                instruction.applied_to(acc)
            })
    }
    fn input_options_resulting_in(&self, target: isize) -> LocationIdRanges {
        let mut options = LocationIdRanges::from(target..=target);
        for Instruction {
            operation,
            condition,
        } in self.instructions.iter().rev()
        {
            let mut new_options = vec![];
            for acc_range in options.ranges.drain(..) {
                let a = operation.inversely_applied_to(*acc_range.start());
                let b = operation.inversely_applied_to(*acc_range.end());
                let prev_range = if a <= b { a..=b } else { b..=a };

                match condition {
                    Some(Condition::LessThan(threshold)) => {
                        // Condition applies → previous
                        if prev_range.end() < threshold {
                            new_options.push(prev_range);
                        } else if prev_range.start() < threshold {
                            new_options.push(*prev_range.start()..=(threshold - 1));
                        }

                        // Condition does not apply → result
                        if threshold <= acc_range.start() {
                            new_options.push(acc_range);
                        } else if acc_range.contains(threshold) {
                            new_options.push(*threshold..=*acc_range.end());
                        }
                    }
                    Some(Condition::GreaterThan(threshold)) => {
                        // Condition applies → previous
                        if threshold < prev_range.start() {
                            new_options.push(prev_range);
                        } else if prev_range.contains(&(threshold + 1)) {
                            new_options.push((threshold + 1)..=*prev_range.end());
                        }

                        // Condition does not apply → result
                        if acc_range.end() <= threshold {
                            new_options.push(acc_range);
                        } else if acc_range.contains(threshold) {
                            new_options.push(*acc_range.start()..=*threshold);
                        }
                    }
                    None => {
                        new_options.push(prev_range);
                    }
                }
            }
            options.replace_with(new_options);
        }
        options
    }
}

impl Instruction {
    fn applied_to(&self, value: isize) -> isize {
        if self
            .condition
            .as_ref()
            .is_none_or(|condition| condition.is_satisfied(value))
        {
            self.operation.applied_to(value)
        } else {
            value
        }
    }
}

impl Operation {
    fn applied_to(&self, prev: isize) -> isize {
        match self {
            Operation::Add(other) => prev + other,
            Operation::SubtractFrom(total) => total - prev,
        }
    }
    fn inversely_applied_to(&self, acc: isize) -> isize {
        match self {
            // acc = prev + other -> prev = acc - other
            Operation::Add(other) => acc - other,
            // acc = total - prev → prev = total - acc
            Operation::SubtractFrom(total) => total - acc,
        }
    }
}

impl Condition {
    fn is_satisfied(&self, value: isize) -> bool {
        match self {
            Condition::LessThan(num) => value < *num,
            Condition::GreaterThan(num) => value > *num,
        }
    }
}

impl From<&str> for Software {
    fn from(input: &str) -> Self {
        let instructions = input
            .trim()
            .lines()
            .map(|line| {
                let parts = line.split_ascii_whitespace().collect::<Vec<_>>();
                assert!(parts.len() >= 5);
                assert_eq!(parts[0], "acc");
                assert_eq!(parts[1], "=");

                let condition = (parts.len() > 5).then(|| {
                    assert_eq!(parts[5], "if");
                    assert_eq!(parts[6], "acc");
                    assert_eq!(parts.len(), 9);
                    let num = parts[8].parse::<isize>().unwrap();
                    if parts[7] == "<" {
                        Condition::LessThan(num)
                    } else {
                        assert_eq!(parts[7], ">");
                        Condition::GreaterThan(num)
                    }
                });

                let operation = if parts[2] == "acc" {
                    assert_eq!(parts[3], "+");
                    let num = parts[4].parse::<isize>().unwrap();
                    Operation::Add(num)
                } else {
                    assert_eq!(parts[3], "-");
                    let num = parts[2].parse::<isize>().unwrap();
                    Operation::SubtractFrom(num)
                };

                Instruction {
                    operation,
                    condition,
                }
            })
            .collect();
        Self { instructions }
    }
}

impl Debug for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{:?} ", self.operation)?;
        if let Some(condition) = &self.condition {
            write!(f, "if {:?} ", condition)?;
        }
        Ok(())
    }
}

impl Debug for Operation {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Operation::Add(value) => write!(f, "prev + {}", value),
            Operation::SubtractFrom(value) => write!(f, "{} - prev", value),
        }
    }
}

impl Debug for Condition {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Condition::LessThan(value) => write!(f, "prev < {}", value),
            Condition::GreaterThan(value) => write!(f, "prev > {}", value),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use itertools::Itertools;

    const EXAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
";

    #[test]
    fn test_part1_example() {
        assert_eq!(3545, solve_part1(EXAMPLE));
    }

    #[test]
    fn test_part1() {
        assert_eq!(10_899_657, solve_part1(INPUT));
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(40, solve_part2(EXAMPLE));
    }

    #[test]
    fn test_part2_options_add_separate() {
        let mut options = LocationIdRanges::default();
        options.replace_with(vec![1..=1, 3..=3]);
        assert_eq!(
            LocationIdRanges {
                ranges: vec![1..=1, 3..=3],
            },
            options
        );
    }

    #[test]
    fn test_part2_adding_overlapping_option_extends_high() {
        let mut options = LocationIdRanges::default();
        options.replace_with(vec![1..=2, 2..=3]);
        assert_eq!(LocationIdRanges::from(1..=3), options);
    }

    #[test]
    fn test_part2_adding_overlapping_option_extends_low() {
        let mut options = LocationIdRanges::default();
        options.replace_with(vec![2..=3, 1..=2]);
        assert_eq!(LocationIdRanges::from(1..=3), options);
    }

    #[test]
    fn test_part2_addging_fully_enclosing_option_extends_high_and_low() {
        let mut options = LocationIdRanges::default();
        options.replace_with(vec![2..=3, 1..=4]);
        assert_eq!(LocationIdRanges::from(1..=4), options);
    }

    #[test]
    fn test_part2_adding_fully_enclosed_option_does_nothing() {
        let mut options = LocationIdRanges::default();
        options.replace_with(vec![1..=4, 2..=3]);
        assert_eq!(LocationIdRanges::from(1..=4), options);
    }

    #[test]
    fn test_part2_adding_neighboring_right_option_merges() {
        let mut options = LocationIdRanges::default();
        options.replace_with(vec![1..=2, 3..=4]);
        assert_eq!(LocationIdRanges::from(1..=4), options);
    }

    #[test]
    fn test_part2_adding_neighboring_left_option_merges() {
        let mut options = LocationIdRanges::default();
        options.replace_with(vec![3..=4, 1..=2]);
        assert_eq!(LocationIdRanges::from(1..=4), options);
    }

    const IDS: [isize; 40] = [
        412, 415, 416, 421, 422, 423, 424, 429, 430, 433, 438, 441, 442, 447, 448, 449, 450, 455,
        456, 459, 460, 463, 464, 469, 470, 471, 472, 477, 478, 481, 486, 489, 490, 495, 496, 497,
        498, 503, 504, 507,
    ];

    #[test]
    fn test_part2_example_software_resolves_ids() {
        let software = Software::from(EXAMPLE);
        for id in IDS {
            assert_eq!(NORTH_POLE_ITEM_NUMBER, software.apply_to(id));
        }
    }

    #[test]
    fn test_part2_example_software_input_options() {
        let options = Software::from(EXAMPLE).input_options_resulting_in(NORTH_POLE_ITEM_NUMBER);
        let ids: Vec<_> = options.ranges.into_iter().flatten().sorted().collect();
        assert_eq!(IDS.into_iter().collect::<Vec<_>>(), ids);
    }

    #[test]
    // #[ignore = "slow, ~57s"]
    fn test_part2() {
        assert_eq!(174_664_516_251_382, solve_part2(INPUT));
    }
}
