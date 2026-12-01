advent_of_code::solution!(1);

use std::collections::{BTreeMap, btree_map::Entry};

use itertools::Itertools;

pub fn parse(input: &str) -> Vec<(u32, u32)> {
    let mut lines = input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|input: &str| input.parse::<u32>().unwrap())
        .collect_vec();

    lines.sort();
    lines
        .into_iter()
        .fold(BTreeMap::new(), |mut acc: BTreeMap<u32, u32>, key| {
            match acc.entry(key) {
                Entry::Vacant(inner) => _ = inner.insert(1),
                Entry::Occupied(mut inner) => *inner.get_mut() += 1,
            };
            acc
        })
        .into_iter()
        .collect_vec()
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut groups = parse(input);
    groups.sort_by_key(|g| g.1);
    let r: u32 = groups.iter().rev().take(3).map(|g| g.0).product();

    Some(r as u64)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut groups = parse(input);
    groups.sort_by_key(|g| g.1);
    let r: u32 = groups.iter().take(3).map(|g| g.0).product();

    Some(r as u64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
