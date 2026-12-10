use crate::tile_grid::TileGrid;
use crate::vec_2d::Vec2D;
use crate::vec_tile_grid::VecTileGrid;
use itertools::Itertools;
use std::collections::{HashSet, VecDeque};
use std::fmt::{Display, Formatter};

const INPUT: &str = include_str!("../input/day10.txt");

pub fn part1() -> usize {
    solve_part1(INPUT)
}

pub fn part2() -> usize {
    solve_part2(INPUT)
}

fn solve_part1(input: &str) -> usize {
    let map = parse(input);
    map.regions
        .into_iter()
        .map(|region| region.sum_of_step_counts())
        .product()
}

fn solve_part2(input: &str) -> usize {
    let map = parse(input);
    map.regions
        .into_iter()
        .map(|region| region.step_count_in_broadcast_mode())
        .product()
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Tile {
    Crystal,
    Path,
    Robot,
    Shelter,
}
impl From<char> for Tile {
    fn from(c: char) -> Self {
        match c {
            '.' => Tile::Path,
            '#' => Tile::Crystal,
            '@' => Tile::Robot,
            'S' => Tile::Shelter,
            _ => unreachable!(),
        }
    }
}
impl Display for Tile {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Tile::Crystal => '#',
                Tile::Path => '.',
                Tile::Robot => '@',
                Tile::Shelter => 'S',
            }
        )
    }
}

#[derive(Debug)]
struct Region {
    grid: VecTileGrid<Tile>,
}

#[derive(Debug)]
struct Traveler {
    steps: usize,
    pos: Vec2D,
}

impl Region {
    fn sum_of_step_counts(&self) -> usize {
        let starts = self.grid.positions(|tile| tile == &Tile::Robot);
        starts
            .into_iter()
            .map(|start| self.count_steps_to_exit(start))
            .sum()
    }
    fn count_steps_to_exit(&self, start: Vec2D) -> usize {
        let mut visited = vec![vec![false; self.grid.width()]; self.grid.height()];
        visited[start.y as usize][start.x as usize] = true;
        let mut queue = VecDeque::from([Traveler {
            steps: 0,
            pos: start,
        }]);

        while let Some(Traveler { steps, pos }) = queue.pop_front() {
            if let Some(Tile::Shelter) = self.grid.tile_at(&pos) {
                return steps;
            }
            visited[pos.y as usize][pos.x as usize] = true;

            for next_pos in pos.crosswise_neighbors().filter(|next_pos| {
                self.grid
                    .tile_at(next_pos)
                    .is_some_and(|tile| *tile != Tile::Crystal)
            }) {
                if !visited[next_pos.y as usize][next_pos.x as usize] {
                    visited[pos.y as usize][pos.x as usize] = true;
                    queue.push_back(Traveler {
                        steps: steps + 1,
                        pos: next_pos,
                    })
                }
            }
        }
        unreachable!()
    }

    fn step_count_in_broadcast_mode(&self) -> usize {
        let starts = self.grid.positions(|tile| tile == &Tile::Robot);
        let mut visited: HashSet<Vec<Vec2D>> = HashSet::from([starts.clone()]);
        let mut queue = VecDeque::from([Travelers {
            steps: 0,
            pos: starts,
        }]);

        while let Some(Travelers { steps, pos }) = queue.pop_front() {
            if pos
                .iter()
                .all(|pos| Tile::Shelter == *self.grid.tile_at(pos).unwrap())
            {
                return steps;
            }

            for next_pos in [Vec2D::NORTH, Vec2D::EAST, Vec2D::SOUTH, Vec2D::WEST]
                .into_iter()
                .map(|dir| {
                    pos.iter()
                        .map(|curr| {
                            let next = *curr + dir;
                            if let Some(Tile::Crystal) = self.grid.tile_at(&next) {
                                *curr
                            } else {
                                next
                            }
                        })
                        .collect::<Vec<Vec2D>>()
                })
            {
                if next_pos != pos && visited.insert(next_pos.clone()) {
                    queue.push_back(Travelers {
                        steps: steps + 1,
                        pos: next_pos,
                    })
                }
            }
        }
        unreachable!()
    }
}

#[derive(Debug)]
struct Travelers {
    steps: usize,
    pos: Vec<Vec2D>,
}

impl From<&str> for Region {
    fn from(lines: &str) -> Self {
        Self {
            grid: VecTileGrid::from(lines),
        }
    }
}
impl Display for Region {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.grid)
    }
}

#[derive(Debug)]
struct Map {
    regions: Vec<Region>,
}
impl Display for Map {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            self.regions.iter().map(|r| r.to_string()).join("\n\n")
        )
    }
}

fn parse(input: &str) -> Map {
    let regions = input.trim().split("\n\n").map(Region::from).collect();
    Map { regions }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
";

    #[test]
    fn test_part1_example() {
        assert_eq!(28 * 36 * 48, solve_part1(EXAMPLE));
    }

    #[test]
    fn test_part1() {
        assert_eq!(52 * 96 * 72 * 148 * 728, solve_part1(INPUT));
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(21 * 16 * 34, solve_part2(EXAMPLE));
    }

    #[test]
    #[ignore = "Slow, over 2 minutes"]
    fn test_part2() {
        assert_eq!(31 * 25 * 32 * 80 * 539, solve_part2(INPUT));
    }
}
