use std::{collections::HashSet, fmt::Display};

use itertools::{Itertools, repeat_n};
use nom::{
    Parser,
    branch::alt,
    bytes::complete::tag,
    character::{
        self, char,
        complete::{digit1, space0},
    },
    combinator::map,
    multi::many1,
    sequence::{delimited, preceded, separated_pair, terminated},
};

advent_of_code::solution!(5);

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Button {
    Append(usize),
    Mult(usize),
    Div(usize),
    Replace { from: String, to: String },
    Octal,
    Bksp,
}

impl Display for Button {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Button::Append(n) => f.write_fmt(format_args!("[{n}]")),
            Button::Mult(n) => f.write_fmt(format_args!("[*{n}]")),
            Button::Div(n) => f.write_fmt(format_args!("[/{n}]")),
            Button::Replace { from, to } => f.write_fmt(format_args!("[{from}->{to}]")),
            Button::Octal => f.write_str("[oct]"),
            Button::Bksp => f.write_str("[bksp]"),
        }
    }
}

impl Button {
    fn act(&self, input: usize) -> usize {
        match self {
            Button::Append(num) => input * 10 + num,
            Button::Mult(num) => input * num,
            Button::Div(num) => input / num,
            Button::Replace { from, to } => input.to_string().replace(from, to).parse().unwrap(),
            Button::Octal => format!("{input:o}").parse().unwrap(),
            Button::Bksp => input / 10,
        }
    }

    fn format_vec(input: &[Self]) {
        println!("{}", input.iter().join(""));
    }

    fn solve(input: &[Self]) -> usize {
        input.iter().fold(0, |acc, b| b.act(acc))
    }
}

fn parse_button(input: &str) -> nom::IResult<&str, Button> {
    alt((
        map(
            separated_pair(digit1, tag("->"), digit1),
            |(from, to): (&str, &str)| Button::Replace {
                from: from.to_string(),
                to: to.to_string(),
            },
        ),
        map(preceded(tag("*"), character::complete::usize), Button::Mult),
        map(preceded(tag("/"), character::complete::usize), Button::Div),
        map(character::complete::usize, Button::Append),
        map(tag("bksp"), |_| Button::Bksp),
        map(tag("oct"), |_| Button::Octal),
    ))
    .parse(input)
}

fn parse_input(input: &str) -> Vec<Button> {
    many1(terminated(
        delimited(char('['), parse_button, char(']')),
        space0,
    ))
    .parse(input)
    .unwrap()
    .1
}

fn combinations(input: Vec<Button>) -> impl Iterator<Item = Vec<Button>> {
    let two = repeat_n(input.clone(), 2).multi_cartesian_product();
    let three = repeat_n(input, 3).multi_cartesian_product();
    two.chain(three)
}

pub fn part_one(input: &str) -> Option<u64> {
    let b = parse_input(input);
    let c = combinations(b);
    let mut result = c
        .map(|b| (Button::solve(&b), b))
        .unique_by(|(num, _)| *num)
        .collect_vec();
    result.sort_by_key(|(num, _)| *num);
    // for (num, buttons) in &result {
    // print!("{num}: ");
    // Button::format_vec(buttons);
    // }

    Some(result.iter().map(|(num, _)| *num as u64).sum::<u64>())
}

#[allow(unused)]
fn print(sequences: &[Vec<Button>]) {
    for buttons in sequences {
        let num = Button::solve(buttons);
        print!("{num:04}: ");
        Button::format_vec(buttons);
    }
}

pub fn part_two(input: &str) -> Option<u64> {
    let b = parse_input(input);
    let mut numbers: HashSet<u64> = HashSet::new();

    let mut sequences = b.iter().cloned().map(|b| vec![b]).collect_vec();

    loop {
        sequences.retain(|buttons| {
            let num = Button::solve(buttons);
            if num >= 10_000 || num == 0 {
                false
            } else {
                numbers.insert(num as u64)
            }
        });
        sequences = sequences
            .into_iter()
            .flat_map(|buttons| {
                b.iter().cloned().map(move |b| {
                    let mut o = buttons.clone();
                    o.push(b);
                    o
                })
            })
            .collect_vec();
        if sequences.is_empty() {
            return Some(numbers.iter().sum());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_buttons() {
        assert_eq!(Button::Append(3).act(0), 3);
        assert_eq!(Button::Append(3).act(3), 33);

        assert_eq!(Button::Mult(11).act(0), 0);
        assert_eq!(Button::Mult(11).act(123), 1353);

        assert_eq!(
            Button::Replace {
                from: 1.to_string(),
                to: 8.to_string()
            }
            .act(101),
            808
        );
        assert_eq!(
            Button::Replace {
                from: 0.to_string(),
                to: 8.to_string()
            }
            .act(0),
            8
        );

        assert_eq!(Button::Bksp.act(26), 2);
        assert_eq!(Button::Bksp.act(2), 0);

        assert_eq!(Button::Octal.act(123), 173);
        assert_eq!(Button::Octal.act(173), 255);
    }

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));

        assert_eq!(result, Some(4268));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(35332647));
    }
}
