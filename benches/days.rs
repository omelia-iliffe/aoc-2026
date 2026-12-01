//! Criterion benchmarks for every solution in `src/bin`. Run with `cargo bench`, or `cargo time` to also
//! collect the results for the readme. Bench ids are `<day>/part<n>`, so `cargo bench -- 01/` scopes to one day.

use std::{fmt::Display, hint::black_box, path::Path};

use advent_of_code::template::{Day, read_file};
use criterion::{Criterion, criterion_group, criterion_main};

include!(concat!(env!("OUT_DIR"), "/bench_days.rs"));

fn bench_day<A: Display, B: Display>(
    c: &mut Criterion,
    day: Day,
    part_one: fn(&str) -> Option<A>,
    part_two: Option<fn(&str) -> Option<B>>,
) {
    if !Path::new("data/inputs").join(format!("{day}.txt")).exists() {
        eprintln!("Skipping day {day}: no input file.");
        return;
    }
    let input = read_file("inputs", day);

    let mut group = c.benchmark_group(day.to_string());
    if part_one(&input).is_some() {
        group.bench_function("part1", |b| b.iter(|| part_one(black_box(&input))));
    }
    if let Some(part_two) = part_two.filter(|f| f(&input).is_some()) {
        group.bench_function("part2", |b| b.iter(|| part_two(black_box(&input))));
    }
    group.finish();
}

criterion_group!(benches, bench_all);
criterion_main!(benches);
