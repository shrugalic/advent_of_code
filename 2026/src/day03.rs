use crate::tile_grid::TileGrid;
use crate::vec_2d::Vec2D;
use crate::vec_tile_grid::VecTileGrid;
use itertools::Itertools;

const INPUT: &str = include_str!("../input/day03.txt");

pub fn part1() -> usize {
    solve_part1(INPUT)
}

pub fn part2() -> usize {
    solve_part2(INPUT)
}

fn solve_part1(input: &str) -> usize {
    count_squares(input, |top_edge| top_edge.y == 0) // only axis-aligned
}

fn solve_part2(input: &str) -> usize {
    count_squares(input, |top_edge| top_edge.y >= 0) // any orientation
}

fn count_squares(input: &str, is_allowed: fn(&Vec2D) -> bool) -> usize {
    let grid = VecTileGrid::from(input);
    let is_tree = |pos: Vec2D| grid.tile_at(&pos) == Some(&'#');
    let trees = grid.positions(|&t| t == '#');
    trees
        .iter()
        .cartesian_product(&trees)
        .map(|(&top_left, &top_right)| (top_left, top_right - top_left))
        // Of a square's four edges, exactly one points right and not up,
        // so requiring this counts each square once
        .filter(|(_, top_edge)| top_edge.x > 0 && is_allowed(top_edge))
        .filter(|&(top_left, top_edge)| {
            let left_edge = Vec2D {
                x: -top_edge.y,
                y: top_edge.x,
            };
            is_tree(top_left + left_edge) && is_tree(top_left + top_edge + left_edge)
        })
        .count()
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#
";

    const EXAMPLE2: &str = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..
";

    #[test]
    fn test_part1_example() {
        assert_eq!(5, solve_part1(EXAMPLE));
    }

    #[test]
    fn test_part1() {
        assert_eq!(355, solve_part1(INPUT));
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(6, solve_part2(EXAMPLE2));
    }

    #[test]
    fn test_part2() {
        assert_eq!(1573, solve_part2(INPUT));
    }
}
