use itertools::Itertools;

advent_of_code::solution!(3);

const CORNER: u8 = b'#';

fn create_grid(input: &str) -> Vec<(usize, usize)> {
    let cols = input.as_bytes().iter().position(|b| b == &b'\n').unwrap();
    input
        .as_bytes()
        .iter()
        .filter(|b| !b.is_ascii_whitespace())
        .enumerate()
        .filter_map(|(idx, b)| (b == &CORNER).then_some((idx / cols, idx % cols)))
        .collect_vec()
}

fn square_count(input: &str) -> usize {
    square_finder(input).len()
}

fn square_finder(input: &str) -> Vec<((usize, usize), usize)> {
    let grid = create_grid(input);
    grid.iter()
        .copied()
        .flat_map(|(row, col)| {
            grid.iter()
                .filter(|(r, c)| *r == row && *c > col)
                .filter_map(|(_, c)| {
                    let square_size = c - col;

                    ((grid.iter().contains(&(row + square_size, col)))
                        && (grid
                            .iter()
                            .contains(&(row + square_size, col + square_size))))
                    .then_some(((row, col), square_size))
                })
                .collect_vec()
        })
        .collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    Some(square_count(input) as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use itertools::Itertools;

    use super::*;

    #[test]
    fn test_part_one() {
        let ones = [
            "#...#
.....
.....
.....
#...#
",
            ".#..#
.....
.....
.#..#
.....",
            ".....
.....
.##..
.##..
.....",
            "#.###
             .##.#
             ##.##
             .#.#.
             .##.#",
        ];

        let twos = [
            "#..#
.##.
.##.
#..#",
            "#...#
.....
..#.#
.....
#.#.#
",
            "#...#..
.......
..#...#
.......
#...#..
.......
..#...#
",
            ".##..
             .##.#
             .....
             #.##.
             ..##.
             ",
        ];

        assert_eq!(square_finder(ones[0]), vec![((0, 0), 4)]);
        assert_eq!(square_finder(ones[1]), vec![((0, 1), 3)]);
        assert_eq!(square_finder(ones[2]), vec![((2, 1), 1)]);
        assert_eq!(square_finder(ones[3]), vec![((1, 1), 3)]);

        for (idx, one) in ones.iter().enumerate() {
            println!("{idx}");
            assert_eq!(square_count(one), 1, "example one.{}", idx)
        }
        for (idx, two) in twos.iter().enumerate() {
            assert_eq!(square_count(two), 2, "{}", idx)
        }

        assert_eq!(
            square_count(
                "#.#.#
.....
#.#.#
.....
#.#.#
"
            ),
            5
        );
        assert_eq!(
            square_count(
                "#####
#####
#####
#####
#####
"
            ),
            30
        );
    }

    // #[test]
    // fn test_part_two() {
    // let result = part_two(&advent_of_code::template::read_file("examples", DAY));
    // assert_eq!(result, None);
    // }
}
