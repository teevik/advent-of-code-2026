//! Harness shared by the per-day binaries in `src/bin/`.

use std::{
    env,
    fmt::Display,
    fs,
    hint::black_box,
    io::Write,
    path::PathBuf,
    process,
    time::{Duration, Instant},
};

/// Generates `main` for a day that reads its input at runtime.
///
/// Each part is a `fn(&str) -> impl Display`. The binary accepts an optional
/// input path (default `inputs/NN.txt`, from the binary's name) and `--bench`.
#[macro_export]
macro_rules! main {
    ($($part:ident),+ $(,)?) => {
        fn main() {
            let runner = $crate::Runner::from_args(env!("CARGO_BIN_NAME"));
            $(runner.part(stringify!($part), $part);)+
        }
    };
}

const WARMUP: Duration = Duration::from_millis(500);
const SAMPLES: usize = 100;

pub struct Runner {
    input: String,
    bench: bool,
}

impl Runner {
    pub fn from_args(bin: &str) -> Self {
        let mut bench = false;
        let mut path = None;
        for arg in env::args().skip(1) {
            match arg.as_str() {
                "--bench" => bench = true,
                _ => path = Some(PathBuf::from(arg)),
            }
        }
        let path = path.unwrap_or_else(|| default_input(bin));
        let input = fs::read_to_string(&path).unwrap_or_else(|err| {
            eprintln!("cannot read {}: {err}", path.display());
            process::exit(1);
        });
        Self { input, bench }
    }

    pub fn part<'a, D: Display>(&'a self, name: &str, part: impl Fn(&'a str) -> D) {
        let input = self.input.as_str();
        let start = Instant::now();
        let answer = part(input).to_string();
        let first = start.elapsed();
        if !self.bench {
            println!("{name}: {answer}  ({first:.2?})");
            return;
        }

        let mut warmup_iters: u32 = 1;
        while start.elapsed() < WARMUP {
            black_box(part(black_box(input)));
            warmup_iters += 1;
        }
        let iters = (warmup_iters / SAMPLES as u32).max(1);
        let mut times = [Duration::ZERO; SAMPLES];
        for time in &mut times {
            let start = Instant::now();
            for _ in 0..iters {
                black_box(part(black_box(input)));
            }
            *time = start.elapsed() / iters;
        }
        times.sort();
        let mean = times.iter().sum::<Duration>() / SAMPLES as u32;
        println!("{name}: {answer}");
        println!(
            "    median {:.2?}   min {:.2?}   max {:.2?}   mean {mean:.2?}   ({SAMPLES} x {iters} runs)",
            times[SAMPLES / 2],
            times[0],
            times[SAMPLES - 1],
        );
        // `aoc bench --save` collects the medians through this file.
        if let Some(path) = env::var_os("AOC_BENCH_OUT") {
            let mut file = fs::File::options().append(true).create(true).open(path).unwrap();
            writeln!(file, "{name} {}", times[SAMPLES / 2].as_nanos()).unwrap();
        }
    }
}

/// `day09_const` -> `<repo>/inputs/09.txt`
fn default_input(bin: &str) -> PathBuf {
    let day: String = bin
        .chars()
        .skip_while(|c| !c.is_ascii_digit())
        .take_while(char::is_ascii_digit)
        .collect();
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(format!("{day}.txt"))
}
