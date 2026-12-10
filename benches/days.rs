//! Criterion benchmarks for every solution in `src/bin`. Run with `cargo bench`, or `cargo time` to also
//! collect the results for the readme. Bench ids are `<day>/part<n>`, so `cargo bench -- 01/` scopes to one day.

use std::{cell::OnceCell, env, hint::black_box, path::Path};

use advent_of_code::template::{Day, read_file};
use criterion::{
    BenchmarkGroup, Criterion, criterion_group, criterion_main, measurement::WallTime,
};

include!(concat!(env!("OUT_DIR"), "/bench_days.rs"));

/// Comma-separated days `cargo time` is benching. Criterion's own filter cannot be read back, so this is how the
/// harness knows which days it may run before registering their benches.
const DAYS_VAR: &str = "AOC_BENCH_DAYS";

fn bench_day<A, B>(
    c: &mut Criterion,
    day: Day,
    part_one: fn(&str) -> Option<A>,
    part_two: Option<fn(&str) -> Option<B>>,
) {
    let mut group = c.benchmark_group(day.to_string());
    match env::var(DAYS_VAR) {
        Ok(days) if !days.split(',').any(|d| d == day.to_string()) => {}
        Ok(_) => {
            // a day `cargo time` asked for: run each part once and register only the solved ones, so unsolved parts
            // are never benched and have no estimates for the readme.
            let Some(input) = read_input(day) else { return };
            if part_one(&input).is_some() {
                group.bench_function("part1", |b| b.iter(|| part_one(black_box(&input))));
            }
            if let Some(part_two) = part_two.filter(|f| f(&input).is_some()) {
                group.bench_function("part2", |b| b.iter(|| part_two(black_box(&input))));
            }
        }
        Err(_) => {
            // plain `cargo bench`: the filter is unknown, and criterion only calls a bench's closure when its id
            // matches it, so all solution code runs inside the closures to keep other days from executing.
            let input = OnceCell::new();
            lazy_bench_part(&mut group, day, 1, part_one, &input);
            if let Some(part_two) = part_two {
                lazy_bench_part(&mut group, day, 2, part_two, &input);
            }
        }
    }
    group.finish();
}

fn read_input(day: Day) -> Option<String> {
    let found = Path::new("data/inputs").join(format!("{day}.txt")).exists();
    if !found {
        eprintln!("\nSkipping day {day}: no input file.");
    }
    found.then(|| read_file("inputs", day))
}

fn lazy_bench_part<T>(
    group: &mut BenchmarkGroup<WallTime>,
    day: Day,
    part: u8,
    func: fn(&str) -> Option<T>,
    input: &OnceCell<Option<String>>,
) {
    // criterion calls the closure once per sample; check the part is solvable only on the first.
    let mut solved = None;
    group.bench_function(format!("part{part}"), |b| {
        let input = input.get_or_init(|| read_input(day));
        let solved = *solved.get_or_insert_with(|| {
            let solved = input.as_deref().and_then(func).is_some();
            if !solved {
                eprintln!("\n{day}/part{part} is unsolved; benching an empty closure instead.");
            }
            solved
        });
        match input {
            Some(input) if solved => b.iter(|| func(black_box(input))),
            // criterion requires every matched bench to iterate.
            _ => b.iter(|| ()),
        }
    });
}

criterion_group!(benches, bench_all);
criterion_main!(benches);
