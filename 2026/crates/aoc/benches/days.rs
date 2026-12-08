use common::{RawInput, Solution};
use divan::Bencher;

fn main() {
    divan::main();
}

fn read_input(day: &str) -> String {
    let path = format!(concat!(env!("CARGO_MANIFEST_DIR"), "/../../inputs/{}.txt"), day);
    std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("Could not read input file `{path}`: {e}"))
}

macro_rules! bench_day {
    ($day:ident::$solution:ident $(, $part:ident)*) => {
        mod $day {
            use super::*;
            use std::sync::OnceLock;

            fn input() -> &'static str {
                static INPUT: OnceLock<String> = OnceLock::new();
                INPUT.get_or_init(|| read_input(stringify!($day)))
            }

            #[divan::bench]
            fn parse() -> ::$day::$solution {
                ::$day::$solution::parse(RawInput::new(divan::black_box(input()))).expect("Valid input")
            }

            $(
                #[divan::bench]
                fn $part(bencher: Bencher) {
                    let solution = ::$day::$solution::parse(RawInput::new(input())).expect("Valid input");
                    bencher.bench_local(|| solution.$part());
                }
            )*
        }
    };
}

bench_day!(day01::Day01, part1, part2);
bench_day!(day02::Day02, part1, part2);
bench_day!(day03::Day03, part1);
bench_day!(day05::Day05, part1, part2);
bench_day!(day07::Day07, part1);
