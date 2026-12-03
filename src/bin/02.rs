advent_of_code::solution!(2);

fn run_program(program: &[u8]) -> u64 {
    let mut pattern = b"roygbv".iter().cycle().enumerate().skip(1);
    let mut distance = 0;
    for instr in program {
        distance = pattern.find(|(_, b)| *b == instr).unwrap().0;
    }

    distance as u64
}

pub fn part_one(input: &str) -> Option<u64> {
    let distance = run_program(input.trim().as_bytes());
    Some(distance)
}

fn key(k: &u8) -> usize {
    b"rvbgyo".iter().position(|p| p == k).unwrap()
}

fn rearrange_program(input: &[u8]) -> Vec<u8> {
    let mut i = input.to_vec();
    i.sort_by_key(key);
    i
}

pub fn part_two(input: &str) -> Option<u64> {
    let program = rearrange_program(input.trim().as_bytes());
    let distance = run_program(&program);
    Some(distance)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        assert_eq!(part_one("obbvb"), Some(16));
        assert_eq!(part_one("roygbv"), Some(11));
        assert_eq!(part_one("vbgyor"), Some(30));
        assert_eq!(part_one("vvvvvv"), Some(35));
    }

    #[test]
    fn test_part_two() {
        fn bytes_to_str(b: &[u8]) -> &str {
            std::str::from_utf8(b).unwrap()
        }
        assert_eq!(bytes_to_str(&rearrange_program(b"vrvbvg")), "rvvvbg");
        assert_eq!(part_two("vrvbvg"), Some(33));
        assert_eq!(part_two("groovyyoyo"), Some(55));
        assert_eq!(part_two("roygbvroygbvroygbv"), Some(103));
    }
}
