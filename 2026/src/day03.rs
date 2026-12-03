use crate::tile_grid::TileGrid;
use crate::vec_2d::Vec2D;
use crate::vec_tile_grid::VecTileGrid;

const INPUT: &str = include_str!("../input/day03.txt");

pub fn part1() -> usize {
    solve_part1(INPUT)
}

pub fn part2() -> usize {
    solve_part2(INPUT)
}

fn solve_part1(input: &str) -> usize {
    let grid = VecTileGrid::from(input);
    let tree_positions = grid.positions(|&t| t == '#');
    let mut count = 0;

    for top_left in &tree_positions {
        for top_right in tree_positions
            .iter()
            .filter(|top_right| top_right.y == top_left.y && top_right.x > top_left.x)
        {
            let side_len = top_right.x - top_left.x;
            let bottom_left = Vec2D {
                x: top_left.x,
                y: top_right.y + side_len,
            };
            if let Some('#') = grid.tile_at(&bottom_left) {
                let bottom_right = Vec2D {
                    x: top_right.x,
                    y: bottom_left.y,
                };
                if let Some('#') = grid.tile_at(&bottom_right) {
                    count += 1;
                }
            }
        }
    }
    count
}

fn solve_part2(input: &str) -> usize {
    let grid = VecTileGrid::from(input);
    let mut count = 0;
    let tree_positions = grid.positions(|&t| t == '#');
    for top_left in &tree_positions {
        for top_right in tree_positions
            .iter()
            // note the > for x, otherwise a square could be counted twice, where the supposed
            // top-left and top-right would actually be top-right and bottom-right
            .filter(|top_right| top_right.y >= top_left.y && top_right.x > top_left.x)
        {
            let top_left_to_top_right = *top_right - *top_left;
            let top_left_to_bottom_left = top_left_to_top_right.turned_left();
            let bottom_left = *top_left + top_left_to_bottom_left;
            if let Some('#') = grid.tile_at(&bottom_left) {
                let bottom_right = *top_right + top_left_to_bottom_left;
                if let Some('#') = grid.tile_at(&bottom_right) {
                    count += 1;
                }
            }
        }
    }
    count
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
