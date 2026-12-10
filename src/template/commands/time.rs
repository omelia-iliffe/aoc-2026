use std::{
    env, fs,
    path::{Path, PathBuf},
    process::{self, Command},
    str::FromStr,
    time::{Duration, SystemTime},
};

use itertools::Itertools;
use tinyjson::JsonValue;

use crate::template::timings::{Timing, Timings};
use crate::template::{
    ANSI_BOLD, ANSI_ITALIC, ANSI_RESET, Day, all_days, get_path_for_bin, readme_benchmarks,
};

pub fn handle(day: Option<Day>, run_all: bool, store: bool) {
    let stored_timings = Timings::read_from_file();

    let days_to_run: Vec<Day> = day.map_or_else(
        || {
            all_days()
                .filter(|day| Path::new(&get_path_for_bin(*day)).exists())
                // when the `--all` flag is not set, filter out days that are fully benched.
                .filter(|day| run_all || !stored_timings.is_day_complete(*day))
                .collect()
        },
        |day| vec![day],
    );

    if days_to_run.is_empty() {
        println!("No days left to bench. Pass `--all` to re-run every day.");
        return;
    }

    // criterion bench ids are `<day>/part<n>`; the filter is a regex.
    let filter = format!("^({})/", days_to_run.iter().join("|"));
    let started = SystemTime::now();

    let status = Command::new("cargo")
        .args(["bench", "--quiet", "--bench", "days", "--", &filter])
        .env("AOC_BENCH_DAYS", days_to_run.iter().join(","))
        .status()
        .expect("failed to run `cargo bench`");
    if !status.success() {
        process::exit(status.code().unwrap_or(1));
    }

    let timings = Timings {
        data: days_to_run
            .iter()
            .filter_map(|day| read_timing(*day, started))
            .collect(),
    };

    println!();
    for timing in &timings.data {
        let part = |p: &Option<String>| p.clone().unwrap_or_else(|| "✖".into());
        println!(
            "{ANSI_BOLD}Day {}{ANSI_RESET}: part 1 {}, part 2 {}",
            timing.day,
            part(&timing.part_1),
            part(&timing.part_2)
        );
    }
    let total_millis = timings.total_millis();
    println!("{ANSI_BOLD}Total (Run):{ANSI_RESET} {ANSI_ITALIC}{total_millis:.2}ms{ANSI_RESET}");

    if store {
        let merged_timings = stored_timings.merge(&timings);
        merged_timings.store_file().unwrap();

        println!();
        match readme_benchmarks::update(merged_timings) {
            Ok(()) => {
                println!("Stored updated benchmarks.");
            }
            Err(_) => {
                eprintln!("Failed to store updated benchmarks.");
            }
        }
    }
}

fn criterion_dir() -> PathBuf {
    env::var_os("CRITERION_HOME").map_or_else(
        || {
            env::var_os("CARGO_TARGET_DIR")
                .map_or_else(|| PathBuf::from("target"), PathBuf::from)
                .join("criterion")
        },
        PathBuf::from,
    )
}

/// Reads the median of each part from criterion's output, ignoring results older than `since`.
fn read_timing(day: Day, since: SystemTime) -> Option<Timing> {
    let [part_1, part_2] = [1, 2].map(|part| {
        let path = criterion_dir()
            .join(day.to_string())
            .join(format!("part{part}"))
            .join("new/estimates.json");
        let fresh = fs::metadata(&path)
            .and_then(|m| m.modified())
            .is_ok_and(|modified| modified >= since);
        fresh.then(|| read_median_nanos(&path)).flatten()
    });

    if part_1.is_none() && part_2.is_none() {
        return None;
    }

    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    let format = |nanos: f64| format!("{:.1?}", Duration::from_nanos(nanos.round() as u64));

    Some(Timing {
        day,
        part_1: part_1.map(format),
        part_2: part_2.map(format),
        total_nanos: part_1.unwrap_or_default() + part_2.unwrap_or_default(),
    })
}

fn read_median_nanos(path: &Path) -> Option<f64> {
    let json = JsonValue::from_str(&fs::read_to_string(path).ok()?).ok()?;
    json["median"]["point_estimate"].get::<f64>().copied()
}
