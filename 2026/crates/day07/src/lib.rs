//! # Day 07 (Lava Flows)
//!
//! The Elves bring the train to a stop at the base of a large volcano. An entire barrel of quantum uncertainty has been
//! buried here under the ash and volcanic rock for security reasons.
//!
//! For additional security reasons (and definitely not just because the Elf responsible for bringing the shovel forgot
//! to bring the shovel), the Elves didn't bring the shovel.
//!
//! Fortunately, there is an emergency backup shovel nearby, which can be found by following the very convenient
//! emergency backup shovel location instructions (your puzzle input) that one of the Elves keeps taped to the inside of
//! his hat at all times.
//!
//! The location instructions describe a set of 2D locations, each named by a unique sequence of capital letters. The
//! locations are described in the following ways:
//!
//! - `X` is at `123,456` means that location `X` is at coordinates `123,456`.
//! - `Y` is `-2,+8` from `X` means that location `Y`'s coordinates can be found by starting at location `X` and then
//!   going `-2,+8` from there. (So, if `X` were at `123,456`, then `Y` would be at `121,464`.)
//! - `Z` is between `X` and `Y` means that location `Z` is exactly halfway between locations `X` and `Y`. (So, if `X`
//!   were at `123,456` and `Y` were at `121,464`, then `Z` would be at `122,460`.)
//!
//! ## Part One
//! As he hands you the document from the inside of his hat, the Elf warns you to be careful; there are a lot of extra
//! unrelated instructions in there for non-shovel things. What are the coordinates of the `SHOVEL`?
//!
//! ## Part Two
//! The Elves excitedly locate the shovel under a pile of excellent metamorphic rocks! Unfortunately, there's another
//! problem.
//!
//! As an even further layer of security, the Elves also don't actually know where the barrel of quantum uncertainty
//! was buried.
//!
//! Fortunately, the Elf who gave you the instructions remembers one important detail: they buried it under a giant
//! `X`.
//!
//! Check your location instructions again. What are the coordinates of the `X`?
mod parser;

use std::fmt::{Debug, Display};

use common::{Input, Solution};
use rustc_hash::{FxHashMap, FxHashSet};

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Invalid input at: \"{0}\"")]
    Parse(String),
    #[error("Infinite loop")]
    Infinite,
    #[error("Missing instructions for requirement \"{0}\"")]
    Missing(String),
}

#[derive(Clone, Copy, PartialEq)]
struct Coord(u32, u32);
impl Coord {
    fn apply(&self, x: i32, y: i32) -> Self {
        Self(((self.0 as i32) + x) as u32, ((self.1 as i32) + y) as u32)
    }

    /// The reverse of [`Self::apply`].
    ///
    /// ```ignore
    /// let a = Coord(4, 7);
    /// let b = Coord(15, 20);
    /// let (x, y) = b.diff(&a);
    /// assert_eq!(b, a.apply(x, y));
    /// ```
    fn diff(&self, other: &Self) -> (i32, i32) {
        (((self.0 as i64) - (other.0 as i64)) as i32, ((self.1 as i64) - (other.1 as i64)) as i32)
    }

    fn between(&self, other: &Self) -> Self {
        Self((self.0 + other.0) / 2, (self.1 + other.1) / 2)
    }
}
impl From<(u32, u32)> for Coord {
    fn from((x, y): (u32, u32)) -> Self {
        Self(x, y)
    }
}
impl From<(&u32, &u32)> for Coord {
    fn from((x, y): (&u32, &u32)) -> Self {
        (*x, *y).into()
    }
}
impl From<&(u32, u32)> for Coord {
    fn from((x, y): &(u32, u32)) -> Self {
        (*x, *y).into()
    }
}
impl Display for Coord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}
impl Debug for Coord {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self}")
    }
}

enum Instruction {
    Between(String, String),
    At(Coord),
    Shift(String, i32, i32),
    Beyond(String, String),
}

#[derive(Default)]
pub struct Day07 {
    instructions: FxHashMap<String, Vec<Instruction>>,
}
impl Day07 {
    fn instruct<'a>(
        &self,
        locations: &mut FxHashMap<String, Coord>,
        target: &str,
        instruction: &'a Instruction,
    ) -> Result<Coord, Vec<&'a str>> {
        let result = match instruction {
            Instruction::At(coord) => {
                tracing::info!(coordinates = %coord, "Location {target} found.");
                Ok(*coord)
            },
            Instruction::Between(a, b) => match (locations.get(a), locations.get(b)) {
                (Some(a), Some(b)) => Ok(a.between(b)),
                (Some(_), None) => Err(vec![b.as_str()]),
                (None, Some(_)) => Err(vec![a.as_str()]),
                (_, _) => Err(vec![a.as_str(), b.as_str()]),
            },
            Instruction::Shift(from, x, y) => match locations.get(from) {
                Some(coord) => Ok(coord.apply(*x, *y)),
                None => Err(vec![from.as_str()]),
            },
            Instruction::Beyond(a, b) => {
                // Figure out the delta between a->b and then apply it to b
                match (locations.get(a), locations.get(b)) {
                    (Some(a), Some(b)) => {
                        // figure out the delta between a->b and then apply it to b
                        let (x, y) = b.diff(a);
                        let beyond = b.apply(x, y);
                        Ok(beyond)
                    },
                    (Some(_), None) => Err(vec![b.as_str()]),
                    (None, Some(_)) => Err(vec![a.as_str()]),
                    (_, _) => Err(vec![a.as_str(), b.as_str()]),
                }
            },
        };
        if let Ok(coords) = &result {
            locations.insert(target.to_string(), *coords);
        }
        result
    }

    fn find(&self, target: &str, locations: &mut FxHashMap<String, Coord>) -> Result<Coord, Error> {
        let instructions: FxHashMap<&str, &[Instruction]> = self
            .instructions
            .iter()
            .filter(|(known, _instruction)| !locations.contains_key(*known))
            .map(|(location, instructions)| (location.as_str(), instructions.as_slice()))
            .collect();
        let mut target_needs = FxHashSet::default();
        target_needs.insert(target);
        let mut dependencies_discovered: FxHashSet<&str> = FxHashSet::default();

        loop {
            let previous_locations_resolved = locations.len();
            let previous_dependencies_discovered = dependencies_discovered.len();
            let current_needs = target_needs.clone();
            for need in current_needs.into_iter() {
                if locations.contains_key(need) {
                    target_needs.remove(need);
                    continue;
                }
                let Some(needed_instructions) = instructions.get(need) else {
                    return Err(Error::Missing(need.to_string()));
                };
                for instruction in needed_instructions.iter() {
                    match self.instruct(locations, need, instruction) {
                        Ok(_) => _ = target_needs.remove(need),
                        Err(required_locations) => {
                            target_needs.extend(required_locations.iter());
                            dependencies_discovered.extend(required_locations);
                        },
                    }
                }
            }
            if locations.len() == previous_locations_resolved
                && dependencies_discovered.len() == previous_dependencies_discovered
            {
                return Err(Error::Infinite);
            }
            if let Some(coord) = locations.get(target) {
                return Ok(*coord);
            }
        }
    }
}
impl Solution for Day07 {
    type Error = Error;

    fn parse(input: impl Input) -> Result<Self, Self::Error> {
        let mut instructions: FxHashMap<_, Vec<_>> = FxHashMap::default();
        parser::parse(input.as_str())?.into_iter().for_each(|(target, instruction)| match instruction {
            // A is at 100,200
            // A = (100,200)
            // A - (100,200) = 0
            Instruction::At(c) => instructions.entry(target.clone()).or_default().push(Instruction::At(c)),
            // B is +17,-161 from A
            // B = A + (17,-161)
            // B - A - (17,-161) = 0
            Instruction::Shift(name, x, y) => {
                instructions.entry(target.clone()).or_default().push(Instruction::Shift(name.to_string(), x, y));
                instructions.entry(name).or_default().push(Instruction::Shift(target, -x, -y));
            },
            // C is between D and E
            // C = (D + E) / 2
            // 2C - D - E = 0
            Instruction::Between(a, b) => {
                instructions.entry(target.clone()).or_default().push(Instruction::Between(a.clone(), b.clone()));
                // Could be off-by-one errors if the between location is rounded down to the nearest integer?!
                instructions.entry(a.clone()).or_default().push(Instruction::Beyond(b.clone(), target.clone()));
                instructions.entry(b).or_default().push(Instruction::Beyond(a, target));
            },
            // F is H plus twice the distance of G to H (inverse of Between)
            // F = H + (H - G) = 2H - G
            // F - 2H + G = 0
            Instruction::Beyond(_, _) => unreachable!(),
        });
        Ok(Self { instructions })
    }

    fn part1(&self) -> String {
        let mut locations: FxHashMap<String, Coord> = FxHashMap::default();
        self.find("SHOVEL", &mut locations).expect("there to be a solution").to_string()
    }

    fn part2(&self) -> String {
        let mut locations = FxHashMap::default();
        let shovel_coords = self.find("SHOVEL", &mut locations).expect("there to be a solution");
        locations.insert("SHOVEL".to_string(), shovel_coords);
        // Well fuck. Part two requires solving linear equations and my god my brain cannot handle that on a work day.
        self.find("X", &mut locations).expect("there to be a solution").to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::RawInput;
    use rstest::rstest;

    const INPUT: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";

    /// For example:
    ///
    /// ```text
    /// A is at 10606,13707
    /// B is +17,-161 from A
    /// C is -91,+60 from D
    /// E is at 10379,13888
    /// G is +0,-0 from H
    /// SHOVEL is between F and C
    /// F is at 9960,13817
    /// D is between E and B
    /// ```
    ///
    /// You can find the SHOVEL by following the instructions as necessary:
    ///
    /// - `SHOVEL` is between `F` and `C`. `F` is at `9960,13817`, but `C` is unknown.
    /// - `C` is `-91,+60` from `D`, but the location of `D` is unknown.
    /// - `D` is between `E` (at `10379,13888`) and `B` (unknown).
    /// - `B` is `+17,-161` from `A` (which is at `10606,13707`). So, `B` must be at `10623,13546`.
    /// - Now that `B` and `E` are known, `D` must be exactly halfway between them at `10501,13717`.
    /// - That means `C` must be at `10410,13777` (`-91,+60` from `D`).
    /// - Since `SHOVEL` is exactly halfway between `F` (`9960,13817`) and `C`, `SHOVEL` must be at `10185,13797.`
    ///
    /// So, in this example, the `SHOVEL` is at `10185,13797`.
    #[rstest]
    fn test_part1() {
        let solution = Day07::parse(RawInput::new(INPUT)).unwrap();
        assert_eq!("10185,13797", solution.part1());
    }

    // There is no example test case for Part Two.

    #[rstest]
    fn coord_diff() {
        let a = Coord(4, 7);
        let b = Coord(15, 20);
        let (x, y) = b.diff(&a);
        assert_eq!(b, a.apply(x, y));
    }
}
