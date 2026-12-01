//! Generates the module list for `benches/days.rs`: one `#[path]` module per solution in `src/bin`.

use std::{env, fmt::Write, fs, path::Path};

fn main() {
    println!("cargo::rerun-if-changed=src/bin");

    let bin_dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("src/bin");
    let mut days: Vec<(String, bool)> = fs::read_dir(&bin_dir)
        .unwrap()
        .filter_map(|entry| {
            let path = entry.ok()?.path();
            let stem = path.file_stem()?.to_str()?;
            if path.extension()? != "rs"
                || stem.len() != 2
                || !stem.bytes().all(|b| b.is_ascii_digit())
            {
                return None;
            }
            let has_part_two = fs::read_to_string(&path).ok()?.contains("fn part_two");
            Some((stem.to_owned(), has_part_two))
        })
        .collect();
    days.sort();

    let mut modules = String::new();
    let mut calls = String::new();
    for (day, has_part_two) in &days {
        let path = bin_dir.join(format!("{day}.rs"));
        let n = day.trim_start_matches('0');
        writeln!(
            modules,
            "#[allow(unused)]\n#[path = {path:?}]\nmod day{day};"
        )
        .unwrap();
        let part_two = if *has_part_two {
            format!("Some(day{day}::part_two)")
        } else {
            "None".into()
        };
        writeln!(
            calls,
            "    bench_day(c, advent_of_code::day!({n}), day{day}::part_one, {part_two});"
        )
        .unwrap();
    }

    let out = format!("{modules}\nfn bench_all(c: &mut criterion::Criterion) {{\n{calls}}}\n");
    fs::write(
        Path::new(&env::var("OUT_DIR").unwrap()).join("bench_days.rs"),
        out,
    )
    .unwrap();
}
