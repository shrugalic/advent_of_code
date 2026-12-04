use itertools::Itertools;

const INPUT: &str = include_str!("../input/day04.txt");

pub fn part1() -> usize {
    solve_part1(INPUT)
}

pub fn part2() -> usize {
    solve_part2(INPUT)
}

fn solve_part1(input: &str) -> usize {
    let barcodes = parse(input);
    barcodes.map(minimum_instruction_length).sum()
}

fn solve_part2(input: &str) -> usize {
    let barcode = parse(input).flatten().collect();
    minimum_instruction_length(barcode)
}

fn minimum_instruction_length(barcode: Vec<char>) -> usize {
    let mut pattern_length = 1;
    while pattern_length <= barcode.len() {
        if barcode.is_printable(pattern_length) {
            return pattern_length;
        }
        pattern_length += 1;
    }
    unreachable!()
}

trait IsPrintable {
    fn is_printable(&self, pattern_length: usize) -> bool;
}

impl IsPrintable for Vec<char> {
    fn is_printable(&self, pattern_length: usize) -> bool {
        let chunks: Vec<_> = self.chunks(pattern_length).collect();
        // Every position of every chunk must have at most one non-? character
        (0..pattern_length).all(|i| {
            chunks
                .iter()
                .filter_map(|chunk| chunk.get(i))
                .filter(|&&c| c != '?')
                .unique()
                .count()
                <= 1
        })
    }
}

fn parse(input: &str) -> impl Iterator<Item = Vec<char>> {
    input.trim().lines().map(|line| line.chars().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
";
    const EXAMPLE2: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

    #[test]
    fn test_part1_example() {
        assert_eq!(3 + 2 + 5 + 4 + 1 + 1, solve_part1(EXAMPLE));
    }

    #[test]
    fn test_part1() {
        assert_eq!(8148, solve_part1(INPUT));
    }

    #[test]
    fn test_part2_example() {
        assert_eq!(16, solve_part2(EXAMPLE2));
    }

    #[test]
    fn test_part2() {
        assert_eq!(1705, solve_part2(INPUT));
    }
}
