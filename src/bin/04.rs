use std::ops::Not;

use itertools::{Itertools, repeat_n};
use regex::Regex;

advent_of_code::solution!(4);

const R: u8 = b'r';
const O: u8 = b'o';
const Y: u8 = b'y';
const G: u8 = b'g';
const B: u8 = b'b';
const V: u8 = b'v';
const Q: u8 = b'?';

const ALL: &[u8] = &[Q, R, O, Y, G, B, V];

fn test_chunk(chunk: &[u8], barcode: &str) -> bool {
    let chunk_repeated = chunk.repeat(barcode.len());
    let re = r"\b".to_string() + &barcode.replace("?", ".");
    let re = Regex::new(&re).unwrap();
    if re.is_match(str::from_utf8(&chunk_repeated).unwrap()) {
        // println!("found chunk {}", str::from_utf8(chunk).unwrap());
        return true;
    }
    false
}

fn solve_barcode(barcode: &str) -> String {
    // dbg!(barcode);
    for chunk_idx in 1..barcode.len() + 1 {
        let chunk = barcode.as_bytes()[..chunk_idx].to_vec();
        if let v = chunk.iter().positions(|c| c == &Q).collect_vec()
            && v.is_empty().not()
        {
            for chunk in repeat_n(ALL, v.len())
                .multi_cartesian_product()
                .map(|swap| {
                    let mut chunk = chunk.clone();
                    swap.iter().zip(&v).for_each(|(char, idx)| {
                        *chunk.get_mut(*idx).unwrap() = **char;
                    });
                    chunk
                })
            {
                // println!("{}", str::from_utf8(&chunk).unwrap());
                if test_chunk(&chunk, barcode) {
                    return String::from_utf8_lossy_owned(chunk);
                }
            }
        } else {
            if test_chunk(&chunk, barcode) {
                return String::from_utf8_lossy_owned(chunk);
            }
        };
        // println!(
        //     "{}: {:?}",
        //     chunks.len(),
        //     chunks
        //         .iter()
        //         .map(|s| str::from_utf8(s).unwrap())
        //         .collect_vec()
        // );
    }
    panic!("no matching chunk found for {}", barcode);
}

pub fn part_one(input: &str) -> Option<u64> {
    let r: usize = input.lines().map(|l| solve_barcode(l).len()).sum();

    Some(r as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let input = input.replace("\n", "");
    let results = input
        .as_bytes()
        .chunks(8)
        .map(|input| solve_barcode(str::from_utf8(input).unwrap()))
        .collect_vec();

    println!("{:?}", results);

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let input = advent_of_code::template::read_file("examples", DAY);
        input
            .lines()
            .zip([3, 2, 5, 4, 1, 1, 5, 3])
            .enumerate()
            .for_each(|(idx, (input, result))| {
                assert_eq!(solve_barcode(input).len(), result, "{}", idx)
            });
    }

    #[test]
    fn test_part_two() {
        let result = part_two(
            "rro??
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

            "
            .trim(),
        );
        // assert_eq!(result, Some(16));
    }
}

// rro???g "g?r?", "g", "?oyy?v", "b?gv", "?vyo", "ror", "r", "rr?v"]
// rrovbrgogryybvro
