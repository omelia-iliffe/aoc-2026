/// Encapsulates code that interacts with solution functions.
use std::fmt::Display;
use std::process::{self, Output};
use std::time::{Duration, Instant};

use crate::template::ANSI_BOLD;
use crate::template::{ANSI_RESET, Day, aoc_cli};

pub fn run_part<I: Copy, T: Display>(func: fn(I) -> Option<T>, input: I, day: Day, part: u8) {
    let part_str = format!("Part {part}");

    let (result, duration) = run_timed(func, input);

    print_result(&result, &part_str, &format!(" ({duration:.1?})"));

    if let Some(result) = result {
        submit_result(result, day, part);
    }
}

fn run_timed<I: Copy, T>(func: fn(I) -> T, input: I) -> (T, Duration) {
    let timer = Instant::now();
    let result = {
        #[cfg(feature = "dhat-heap")]
        let _profiler = dhat::Profiler::new_heap();

        func(input)
    };
    (result, timer.elapsed())
}

fn print_result<T: Display>(result: &Option<T>, part: &str, duration_str: &str) {
    match result {
        Some(result) if result.to_string().contains('\n') => {
            println!("{part}: ▼ {duration_str}");
            println!("{result}");
        }
        Some(result) => println!("{part}: {ANSI_BOLD}{result}{ANSI_RESET}{duration_str}"),
        None => println!("{part}: ✖"),
    }
}

/// Parse the arguments passed to `solve` and try to submit one part of the solution if:
///  1. we are in `--release` mode.
///  2. aoc-cli is installed.
fn submit_result<T: Display>(
    result: T,
    day: Day,
    part: u8,
) -> Option<Result<Output, aoc_cli::AocCommandError>> {
    let part_submit = match pico_args::Arguments::from_env().opt_value_from_str::<_, u8>("--submit")
    {
        Ok(Some(part_submit)) => part_submit,
        Ok(None) => return None,
        Err(_) => {
            eprintln!("Unexpected command-line input. Format: cargo solve 1 --submit 1");
            process::exit(1);
        }
    };

    if part_submit != part {
        return None;
    }

    if aoc_cli::check().is_err() {
        eprintln!(
            "command \"aoc\" not found or not callable. Try running \"cargo install aoc-cli\" to install it."
        );
        process::exit(1);
    }

    println!("Submitting result via aoc-cli...");
    Some(aoc_cli::submit(day, part, &result.to_string()))
}
