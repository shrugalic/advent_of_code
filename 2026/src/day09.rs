use crate::tile_grid::TileGrid;
use crate::vec_2d::Vec2D;
use crate::vec_tile_grid::VecTileGrid;

const INPUT: &str = include_str!("../input/day09.txt");

pub fn part1() -> usize {
    solve_part1(INPUT)
}

pub fn part2() -> usize {
    solve_part2(INPUT)
}

fn solve_part1(input: &str) -> usize {
    let mainboard = parse(input);
    let deduced = deduce_traces_in(mainboard);
    print_time_of(deduced)
}

fn solve_part2(input: &str) -> usize {
    let mainboard = parse(input);
    let deduced = deduce_traces_in(mainboard);
    let repaired = fully_repair(deduced);
    print_time_of(repaired)
}

const CLOSED_ABOVE: [char; 4] = ['#', 'F', '7', '-'];
const CLOSED_BELOW: [char; 4] = ['#', 'J', 'L', '-'];
const CLOSED_RIGHT: [char; 4] = ['#', 'J', '7', '|'];
const CLOSED_LEFT: [char; 4] = ['#', 'L', 'F', '|'];

fn deduce_traces_in(mut mainboard: VecTileGrid<char>) -> VecTileGrid<char> {
    let mut deduced;

    loop {
        deduced = mainboard.clone();
        for pos in mainboard.lines.iter().enumerate().flat_map(|(y, line)| {
            line.iter()
                .enumerate()
                .filter_map(move |(x, &tile)| (tile == '.').then_some(Vec2D::new(x, y)))
        }) {
            let left = *deduced.tile_at(&pos.left_neighbor()).unwrap_or(&'#');
            let right = *deduced.tile_at(&pos.right_neighbor()).unwrap_or(&'#');
            let above = *deduced.tile_at(&pos.above_neighbor()).unwrap_or(&'#');
            let below = *deduced.tile_at(&pos.below_neighbor()).unwrap_or(&'#');

            let connects_left = || ['F', 'L', '-'].contains(&left);
            let connects_right = || ['7', 'J', '-'].contains(&right);
            let connects_down = || ['L', 'J', '|'].contains(&below);
            let connects_up = || ['F', '7', '|'].contains(&above);

            let tile = deduced.mut_tile_at(&pos).unwrap();

            if CLOSED_RIGHT.contains(&left) && CLOSED_BELOW.contains(&above)
                || connects_down() && connects_right()
            {
                *tile = 'F';
            } else if CLOSED_LEFT.contains(&right) && CLOSED_BELOW.contains(&above)
                || connects_left() && connects_down()
            {
                *tile = '7';
            } else if CLOSED_RIGHT.contains(&left) && CLOSED_ABOVE.contains(&below)
                || connects_up() && connects_right()
            {
                *tile = 'L';
            } else if CLOSED_LEFT.contains(&right) && CLOSED_ABOVE.contains(&below)
                || connects_left() && connects_up()
            {
                *tile = 'J';
            } else if ['F', 'L', '-'].contains(&left) && ['7', 'J', '-'].contains(&right)
                || CLOSED_ABOVE.contains(&below) && CLOSED_BELOW.contains(&above)
            {
                *tile = '-';
            } else if ['F', '7', '|'].contains(&above) && ['L', 'J', '|'].contains(&below)
                || CLOSED_LEFT.contains(&right) && CLOSED_RIGHT.contains(&left)
            {
                *tile = '|';
            }
        }
        if deduced == mainboard {
            break;
        }
        mainboard = deduced;
    }

    deduced
}

fn fully_repair(mainboard: VecTileGrid<char>) -> VecTileGrid<char> {
    // TODO
    mainboard
}

fn print_time_of(grid: VecTileGrid<char>) -> usize {
    let mut time = 0;
    for y in 0..grid.height() {
        for x in 0..grid.width() {
            let pos = Vec2D::new(x, y);
            let tile = grid.tile_at(&pos).unwrap();
            time += base_print_time_of(tile) * position_factor_of(&pos);
        }
    }
    time
}

fn base_print_time_of(trace: &char) -> usize {
    match trace {
        '|' => 2,
        '-' => 3,
        'F' => 5,
        '7' => 7,
        'L' => 11,
        'J' => 13,
        '#' => 0,
        '.' => 0,
        _ => unreachable!(),
    }
}

fn position_factor_of(pos: &Vec2D) -> usize {
    (1 + pos.y + pos.x * 1000) as usize
}

fn parse(input: &str) -> VecTileGrid<char> {
    VecTileGrid::from(input)
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE1: &str = "\
...
.#.
...
";

    const EXAMPLE1_DEDUCED: &str = "\
F-7
|#|
L-J
";

    const EXAMPLE2: &str = "\
...#..
......
F...F.
L..7..
......
...#..
";

    const EXAMPLE2_DEDUCED: &str = "\
F-7#F7
L.....
F..JF.
L..7..
F.....
L-J#LJ
";

    const EXAMPLE2_REPAIRED: &str = "\
F-7#F7
L7|FJ|
FJLJFJ
L7F7L7
FJ|L7|
L-J#LJ
";

    const EXAMPLE3: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
";

    const EXAMPLE3_DEDUCED: &str = "\
F7F-.....7
|||F..|L..
..||FJL-..
...LJF-..J
L..7#L..-7
F..JF-.F7|
|F7#L..|||
|||F...JLJ
||||..---7
LJLJL----J
";

    const EXAMPLE3_REPAIRED: &str = "\
F7F-7F7F-7
|||FJ||L7|
||||FJL-J|
|LJLJF---J
L--7#L---7
F--JF-7F7|
|F7#L7||||
|||F7|LJLJ
|||||L---7
LJLJL----J
";

    #[test]
    fn test_part1_deduced_example1_print_time() {
        assert_eq!(50_104, print_time_of(parse(EXAMPLE1_DEDUCED)));
    }

    #[test]
    fn test_part1_deduced_example2_print_time() {
        assert_eq!(290_521, print_time_of(parse(EXAMPLE2_DEDUCED)));
    }

    #[test]
    fn test_part1_deduced_example3_print_time() {
        assert_eq!(1_853_455, print_time_of(parse(EXAMPLE3_DEDUCED)));
    }

    #[test]
    fn test_part1_repaired_example2_print_time() {
        assert_eq!(662_985, print_time_of(parse(EXAMPLE2_REPAIRED)));
    }

    #[test]
    fn test_part1_repaired_example3_print_time() {
        assert_eq!(2_663_193, print_time_of(parse(EXAMPLE3_REPAIRED)));
    }

    #[test]
    fn test_part1_example1_deduce_traces() {
        let mainboard = parse(EXAMPLE1);
        let deduced = deduce_traces_in(mainboard);
        assert_eq!(
            format!("{}", deduced),
            format!("{}", parse(EXAMPLE1_DEDUCED))
        );
    }
    #[test]
    fn test_part1_example2_deduce_traces() {
        let mainboard = parse(EXAMPLE2);
        let deduced = deduce_traces_in(mainboard);
        assert_eq!(
            format!("{}", deduced),
            format!("{}", parse(EXAMPLE2_DEDUCED))
        );
    }
    #[test]
    fn test_part1_example3_deduce_traces() {
        let mainboard = parse(EXAMPLE3);
        let deduced = deduce_traces_in(mainboard);
        assert_eq!(
            format!("{}", deduced),
            format!("{}", parse(EXAMPLE3_DEDUCED))
        );
    }

    #[test]
    fn test_part1() {
        assert_eq!(7_988_213_261, solve_part1(INPUT));
    }

    #[test]
    fn test_part2_example2() {
        assert_eq!(662_985, solve_part2(EXAMPLE2));
    }

    #[test]
    fn test_part2_example3() {
        assert_eq!(2_663_193, solve_part2(EXAMPLE3));
    }

    #[test]
    fn test_part2_example2_fully_repair() {
        let deduced = parse(EXAMPLE2_DEDUCED);
        let repaired = fully_repair(deduced);
        assert_eq!(
            format!("{}", repaired),
            format!("{}", parse(EXAMPLE2_REPAIRED))
        );
    }

    #[test]
    fn test_part2_example3_fully_repair() {
        let deduced = parse(EXAMPLE3_DEDUCED);
        let repaired = fully_repair(deduced);
        assert_eq!(
            format!("{}", repaired),
            format!("{}", parse(EXAMPLE3_REPAIRED))
        );
    }

    #[test]
    fn test_part2() {
        assert_eq!(1, solve_part2(INPUT));
    }
}
