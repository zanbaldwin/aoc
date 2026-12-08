use clap::Parser;
use common::{FileInput, Input, Solution};
use std::path::PathBuf;
use std::process::ExitCode;
use tracing::info;
use tracing_subscriber::EnvFilter;
use tracing_subscriber::filter::LevelFilter;

#[derive(Parser)]
#[command(about = "Advent of Code 2026")]
struct Args {
    /// Puzzle day
    #[arg(value_parser = clap::value_parser!(u8).range(1..=25))]
    day: u8,
    /// Puzzle part
    #[arg(value_parser = clap::value_parser!(u8).range(1..=2))]
    part: u8,
    /// Input file [default: inputs/dayNN.txt]
    input: Option<PathBuf>,
}

fn default_input(day: u8) -> PathBuf {
    PathBuf::from(concat!(env!("CARGO_MANIFEST_DIR"), "/../../inputs")).join(format!("day{day:02}.txt"))
}

fn run<S: Solution>(part: u8, input: FileInput) -> Result<String, ExitCode> {
    let Ok(solution) = S::parse(input) else {
        return Err(ExitCode::FAILURE);
    };
    info!("Input parsed");
    match part {
        1 => Ok(solution.part1()),
        2 => Ok(solution.part2()),
        _ => Err(ExitCode::FAILURE),
    }
}

fn main() -> ExitCode {
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::builder().with_default_directive(LevelFilter::WARN.into()).from_env_lossy())
        .with_writer(std::io::stderr)
        .init();

    let args = Args::parse();
    let path = args.input.unwrap_or_else(|| default_input(args.day));
    let input = match FileInput::open(&path) {
        Ok(input) => input,
        Err(e) => {
            eprintln!("Could not read input file `{}`: {e}", path.display());
            return ExitCode::FAILURE;
        },
    };
    info!(path = %input.path().display(), day = args.day, part = args.part, size = input.as_str().len(), "Read input");

    let answer = match args.day {
        1 => run::<day01::Day01>(args.part, input),
        2 => run::<day02::Day02>(args.part, input),
        3 => run::<day03::Day03>(args.part, input),
        5 => run::<day05::Day05>(args.part, input),
        7 => run::<day07::Day07>(args.part, input),
        day => {
            eprintln!("Day {day} is not solved yet.");
            return ExitCode::FAILURE;
        },
    };
    match answer {
        Err(code) => code,
        Ok(answer) => {
            println!("{answer}");
            ExitCode::SUCCESS
        },
    }
}
