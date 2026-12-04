//! # Day 02 (Fulminating Farmland)
//!
//! You ride the train to its first stop: a large farm surrounded by fields. The Elves explain that you're not actually
//! here for anything the farm grows; apparently, this farm also collects thunder from passing storms. This explains the
//! surprisingly rumbly crates being loaded onto the train.
//!
//! In an attempt to distance yourself from the noise, you take a walk and explore some of the farm. After a few
//! minutes, you come across some Elves tinkering with an interesting-looking robot.
//!
//! From a brief conversation, you learn that the robot's job is to follow a long series of colorful waypoints,
//! automatically watering, fertilizing, and weeding as it travels. The Elves are trying to figure out how far the
//! robot's current program will take it.
//!
//! The waypoints appear in a repeating pattern of six colors: red (`r`), orange (`o`), yellow (`y`), green (`g`), blue
//! (`b`), and violet (`v`). The robot starts at a red waypoint. So, the first few waypoints look like this:
//!
//! ```text
//! roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv...
//! ```
//!
//! The robot has a program (your puzzle input) which tells it which color of waypoint to go to next. The robot always
//! goes to the very next waypoint of the indicated color. So, if the robot were at a red waypoint, an instruction of
//! `o` would cause it to travel a distance of `1` (to the waypoint directly in front of it), while an instruction of
//! `r` would cause it to travel a distance of `6` before it found the next red waypoint.
//!
//! ## Part One
//! However, the robot's actual program is much longer. Starting at a red waypoint, what distance would the program
//! cause the robot to travel?
//!
//! ## Part Two
//! Unfortunately, you've confirmed the Elves' suspicions: this program simply won't take the robot far enough.
//!
//! The Elves would just give the robot a longer program, but some of the keys on their keyboard are broken, so they
//! can't type the letters they need. The only thing they can do is rearrange the colors in the existing program.
//!
//! However, they do know a trick for making the robot travel long distances. Whenever the robot is about to move, it
//! should always get the instruction that would cause it to move the furthest. So, if the robot is at an orange
//! waypoint, it would be best if the robot's next instruction were `o` (for distance 6); if there aren't any `o`
//! instructions left, the next-best instruction would be `r` (for distance 5), and so on.
//!
//! So, your job is to rearrange the colors in the robot's program so that each color causes the robot to move as far as
//! possible.
use common::{Input, Solution};
use indexmap::IndexSet;
use rustc_hash::{FxBuildHasher, FxHashMap};
use std::char::ParseCharError;
use std::cmp::Reverse;
use std::fmt::{Display, Formatter, Result as FmtResult};
use std::hash::Hash;
#[cfg(not(feature = "unstable"))]
use std::iter::repeat_n;
use std::str::FromStr;

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
enum Colour {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}
impl Colour {
    fn from_char(c: char) -> Result<Self, ParseCharError> {
        match c {
            'r' | 'R' => Ok(Self::Red),
            'o' | 'O' => Ok(Self::Orange),
            'y' | 'Y' => Ok(Self::Yellow),
            'g' | 'G' => Ok(Self::Green),
            'b' | 'B' => Ok(Self::Blue),
            'v' | 'V' => Ok(Self::Violet),
            _ => Err(char::from_str("123").unwrap_err()),
        }
    }

    fn to_char(self) -> char {
        match self {
            Self::Red => 'r',
            Self::Orange => 'o',
            Self::Yellow => 'y',
            Self::Blue => 'b',
            Self::Green => 'g',
            Self::Violet => 'v',
        }
    }
}
impl FromStr for Colour {
    type Err = ParseCharError;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Self::from_char(char::from_str(s)?)
    }
}
impl Display for Colour {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(f, "{}", self.to_char())
    }
}

struct StateMachine<T> {
    order: IndexSet<T>,
    distances: FxHashMap<(T, T), usize>,
}
impl<T> StateMachine<T>
where
    T: Copy + Eq + Hash,
{
    fn build(items: impl IntoIterator<Item = T>) -> Self {
        let order = IndexSet::from_iter(items);
        let count = order.len();
        //let indexed = order.into_iter().enumerate().map(|(i, c)| (c, i)).collect::<IndexMap<Colour, usize>>();
        let mut distances = FxHashMap::with_capacity_and_hasher(count.pow(2), FxBuildHasher);
        for (i, start) in order.iter().enumerate() {
            for (j, land) in order.iter().enumerate() {
                // How can I do this in one non-branching statement using modulo?
                // Start with j, add count to take it into the next set (to avoid underflow).
                // Minus the starting position (+1 to turn 0-index to distance).
                // Modulo it, to take it back into the original set.
                // +1 again to turn 0-index result to distance.
                let distance = (((count + j) - (i + 1)) % count) + 1;
                distances.insert((*start, *land), distance);
            }
        }
        Self { order, distances }
    }

    fn distance(&self, start: &T, end: &T) -> usize {
        *self.distances.get(&(*start, *end)).expect("All combinations to be calculated")
    }

    #[cfg(not(feature = "unstable"))]
    fn order_furthest_first<'a>(&'a self, from: &T) -> Option<impl Iterator<Item = &'a T> + use<'a, T>> {
        let i = self.order.get_index_of(from)?;
        let (up_to, after) = self.order.as_slice().split_at(i + 1);
        Some(up_to.iter().rev().chain(after.iter().rev()))
    }
}
impl<T> StateMachine<T> {
    fn count(&self) -> usize {
        self.order.len()
    }
}
impl<T> Display for StateMachine<T>
where
    T: Display,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        let mut s = String::with_capacity(self.order.len());
        for item in self.order.iter() {
            s.push_str(item.to_string().as_str());
        }
        write!(f, "{s}")
    }
}

pub struct Day02 {
    sequence: Vec<Colour>,
    machine: StateMachine<Colour>,
}
impl Day02 {
    fn run(&self, start: Colour, sequence: &[Colour]) -> usize {
        let (distance, _position) = sequence.iter().fold((0, &start), |(total, position), instruction| {
            (total + self.machine.distance(position, instruction), instruction)
        });
        distance
    }

    fn optimize(&self, start: Colour, sequence: &[Colour]) -> Vec<Colour> {
        let mut optimized = Vec::with_capacity(sequence.len());
        #[cfg(feature = "unstable")]
        {
            optimized.extend_from_slice(sequence);
            // The following compiles without nightly, why are unstable functions available on stable??
            optimized.sort_unstable_by_key(|instruction| Reverse(self.machine.distance(&start, instruction)));
        }
        #[cfg(not(feature = "unstable"))]
        {
            let mut counts = FxHashMap::with_capacity_and_hasher(self.machine.count(), FxBuildHasher);
            for instruction in sequence.iter() {
                *counts.entry(*instruction).or_insert(0usize) += 1;
            }
            let mut waypoint = start;
            while !counts.is_empty() {
                let Some(i) = self
                    .machine
                    .order_furthest_first(&waypoint)
                    .and_then(|mut order| order.find(|instruction| counts.contains_key(*instruction)))
                else {
                    break;
                };
                optimized.extend(repeat_n(*i, counts.remove(i).expect("Already found by contains_key")));
                waypoint = *i;
            }
        }
        optimized
    }
}
impl Solution for Day02 {
    type Error = ParseCharError;

    fn parse(input: impl Input) -> Result<Self, Self::Error> {
        let sequence = input.as_str().trim().chars().map(Colour::from_char).collect::<Result<Vec<_>, _>>()?;
        tracing::info!(length = sequence.len(), "Sequence parsed");
        let machine = StateMachine::build([
            Colour::Red,
            Colour::Orange,
            Colour::Yellow,
            Colour::Green,
            Colour::Blue,
            Colour::Violet,
        ]);
        tracing::info!(steps = machine.count(), order = machine.to_string(), "State machine built");
        Ok(Self { sequence, machine })
    }

    fn part1(&self) -> String {
        self.run(Colour::Red, &self.sequence).to_string()
    }

    fn part2(&self) -> String {
        let start = Colour::Red;
        let optimized = self.optimize(start, &self.sequence);
        self.run(start, &optimized).to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::RawInput;
    use rstest::rstest;

    /// For example, using `^` to mark the robot's current position, suppose the robot had a program of `obbvb`:
    ///
    /// ```text
    /// roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
    /// ^ initial robot position
    ///
    /// roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
    ///  ^ robot travels distance 1 to next orange waypoint
    ///
    /// roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
    ///     ^ robot travels distance 3 to next blue waypoint
    ///
    /// roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
    ///           ^ robot travels distance 6 to next blue waypoint
    ///
    /// roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
    ///            ^ robot travels distance 1 to next violet waypoint
    ///
    /// roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
    ///                 ^ robot travels distance 5 to next blue waypoint
    /// ```
    ///
    /// After these instructions, the robot has traveled a total distance of `16`.
    #[rstest]
    #[case("obbvb", 16)]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn test_part1(#[case] input: &str, #[case] distance: u16) {
        assert_eq!(
            distance.to_string().as_str(),
            Day02::parse(RawInput::new(input)).expect("Valid test input").part1().as_str()
        );
    }

    /// For example, suppose the robot had an initial program of rybryb:
    ///
    /// The robot starts at a red waypoint.
    /// The first instruction in the rearranged program could be `r` (distance 6), `y` (distance 2), or `b` (distance
    /// 4), so the first instruction should be `r`.
    /// The next instruction could again be `r` (distance 6), `y` (distance 2), or `b` (distance 4), so the next
    /// instruction should be `r`.
    /// Next, there are no more `r` instructions left to use; the options are `y` (distance 2) or `b` (distance 4). So,
    /// the next instruction should be `b`.
    /// Now, the options are `b` (distance 6) or `y` (distance 4), so the next instruction should again be `b`.
    /// Finally, the only instructions left are all `y`, so the last two instructions will both be `y` (distance 4, then
    /// distance 6).
    ///
    /// So, the program rybryb could be rearranged into `rrbbyy`, giving a total distance of 32.
    #[rstest]
    #[case("rybryb", 32)]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn test_part2(#[case] input: &str, #[case] distance: u16) {
        assert_eq!(
            distance.to_string().as_str(),
            Day02::parse(RawInput::new(input)).expect("Valid test input").part2().as_str()
        );
    }

    #[rstest]
    #[case("rybryb", "rrbbyy")]
    #[case("vrvbvg", "rvvvbg")]
    fn test_optimization(#[case] original: &str, #[case] expected: &str) {
        let solution = Day02::parse(RawInput::new(original)).unwrap();
        let optimized = solution.optimize(Colour::Red, &solution.sequence);
        let optimized: String = optimized.iter().map(|i| i.to_char()).collect();
        assert_eq!(optimized, expected);
    }
}
