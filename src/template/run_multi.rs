use std::{collections::HashSet, io};

use crate::template::{ANSI_BOLD, ANSI_RESET, Day};

use super::all_days;

pub fn run_multi(days_to_run: &HashSet<Day>, is_release: bool) {
    let mut need_space = false;

    // NOTE: use non-duplicate, sorted day values.
    all_days()
        .filter(|day| days_to_run.contains(day))
        .for_each(|day| {
            if need_space {
                println!();
            }
            need_space = true;

            println!("{ANSI_BOLD}Day {day}{ANSI_RESET}");
            println!("------");

            let output = child_commands::run_solution(day, is_release).unwrap();

            if output.is_empty() {
                println!("Not solved.");
            }
        });
}

#[allow(dead_code)]
#[derive(Debug)]
pub enum Error {
    BrokenPipe,
    IO(io::Error),
}

impl From<std::io::Error> for Error {
    fn from(e: std::io::Error) -> Self {
        Error::IO(e)
    }
}

/// All solutions live in isolated binaries.
/// This module encapsulates interaction with these binaries,
pub mod child_commands {
    use super::Error;
    use crate::template::{Day, get_path_for_bin};
    use std::{
        io::{BufRead, BufReader},
        path::Path,
        process::{Command, Stdio},
        thread,
    };

    /// Run the solution bin for a given day
    pub fn run_solution(day: Day, is_release: bool) -> Result<Vec<String>, Error> {
        // skip command invocation for days that have not been scaffolded yet.
        if !Path::new(&get_path_for_bin(day)).exists() {
            return Ok(vec![]);
        }

        let day_padded = day.to_string();
        let mut args = vec!["run", "--quiet", "--bin", &day_padded];

        if is_release {
            args.push("--release");
        }

        // spawn child command with piped stdout/stderr.
        // forward output to stdout/stderr while grabbing stdout lines.

        let mut cmd = Command::new("cargo")
            .args(&args)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;

        let stdout = BufReader::new(cmd.stdout.take().ok_or(super::Error::BrokenPipe)?);
        let stderr = BufReader::new(cmd.stderr.take().ok_or(super::Error::BrokenPipe)?);

        let mut output = vec![];

        let thread = thread::spawn(move || {
            stderr.lines().for_each(|line| {
                eprintln!("{}", line.unwrap());
            });
        });

        for line in stdout.lines() {
            let line = line.unwrap();
            println!("{line}");
            output.push(line);
        }

        thread.join().unwrap();
        cmd.wait()?;

        Ok(output)
    }
}
