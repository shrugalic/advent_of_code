use crate::vec_2d::Vec2D;
use std::collections::HashMap;
use std::str::FromStr;

const INPUT: &str = include_str!("../input/day07.txt");

pub fn part1() -> Vec2D {
    solve_part1(INPUT)
}

pub fn part2() -> Vec2D {
    solve_part2(INPUT)
}

fn solve_part1(input: &str) -> Vec2D {
    let all_instructions = parse(input);
    resolve("SHOVEL", &all_instructions)
}

fn solve_part2(input: &str) -> Vec2D {
    let all_instructions = parse(input);

    todo!()
}

fn resolve<'a>(location: Location<'a>, all_instructions: &LocationInstructions<'a>) -> Vec2D {
    let instructions = &all_instructions[location];
    assert_eq!(instructions.len(), 1); // This holds for part 1
    match instructions[0] {
        Placement::At { pos } => pos,
        Placement::Between { loc1, loc2 } => {
            let sum = resolve(loc1, all_instructions) + resolve(loc2, all_instructions);
            Vec2D {
                x: sum.x / 2,
                y: sum.y / 2,
            }
        }
        Placement::Offset { offset, from } => resolve(from, all_instructions) + offset,
    }
}

type Location<'a> = &'a str;
type LocationInstructions<'a> = HashMap<Location<'a>, Vec<Placement<'a>>>;

#[derive(Debug)]
enum Placement<'a> {
    At {
        pos: Vec2D,
    },
    Between {
        loc1: Location<'a>,
        loc2: Location<'a>,
    },
    Offset {
        offset: Vec2D,
        from: Location<'a>,
    },
}

impl<'a> From<&'a str> for Placement<'a> {
    fn from(line: &'a str) -> Self {
        let parts: Vec<_> = line.split_ascii_whitespace().collect();
        assert_eq!(parts[0], "is");
        match parts[1] {
            "at" => Placement::At {
                pos: Vec2D::from_str(parts[2]).unwrap(),
            },
            "between" => {
                assert_eq!(parts[3], "and");
                Placement::Between {
                    loc1: parts[2],
                    loc2: parts[4],
                }
            }
            _ => {
                assert_eq!(parts[2], "from");
                Placement::Offset {
                    offset: Vec2D::from_str(parts[1]).unwrap(),
                    from: parts[3],
                }
            }
        }
    }
}

fn parse(input: &str) -> LocationInstructions<'_> {
    let mut all_instructions = LocationInstructions::new();
    // 786 lines, but only 608 unique locations, thus mapping from location to a
    // list of instructions, instead of a single instruction
    for line in input.trim().lines() {
        let (location, instruction) = line.split_once(' ').unwrap();
        all_instructions
            .entry(location)
            .or_default()
            .push(Placement::from(instruction))
    }

    all_instructions
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
";

    #[test]
    fn test_part1_example() {
        assert_eq!(Vec2D::new(10185, 13797), solve_part1(EXAMPLE));
    }

    #[test]
    fn test_part1() {
        assert_eq!(Vec2D::new(13156, 13841), solve_part1(INPUT));
    }

    #[test]
    fn test_part2() {
        assert_eq!(Vec2D::new(1, 1), solve_part2(INPUT));
    }
}
