//! # Day 03 (Foggy Forest)
//!
//! The train comes to a stop in a large, misty forest. The Elves are here for petrichor, and they need the highest
//! quality petrichor possible. The best petrichor comes from natural forests, but the Elves are having trouble
//! remembering whether this part of the forest is natural or artificial.
//!
//! The local afforestation protocols call for trees in artificial forests to be somewhat evenly spaced, causing them to
//! sometimes appear in predictable arrangements. Even if the forest has been left unattended for a while, these
//! predictable arrangements can sometimes still be detected.
//!
//! That's where you come in. The Elves hand you a map of all of the trees in the area (your puzzle input).
//!
//! ## Part One
//! The map is a grid where each position either contains a tree (#) or just ground (.). Your job is to count the number
//! of times that four trees occur exactly at the four corners of a grid-aligned square.
//!
//! Analyze your map of all the trees in the area. How many squares does the map contain?
use common::{Grid, Input, Position, Solution};
use std::fmt;

#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("Invalid tile: `{0}`")]
    InvalidTile(char),
}

#[derive(PartialEq)]
enum Tile {
    Ground,
    Tree,
}
impl Tile {
    fn from_char(input: char) -> Result<Self, Error> {
        match input {
            '.' => Ok(Self::Ground),
            '#' => Ok(Self::Tree),
            c => Err(Error::InvalidTile(c)),
        }
    }
}
impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::Ground => '.',
                Self::Tree => '#',
            }
        )
    }
}
type Map = Grid<Tile>;

pub struct Day03 {
    map: Map,
}
impl Solution for Day03 {
    type Error = Error;

    fn parse(input: impl Input) -> Result<Self, Self::Error> {
        let map = Map::from_input(input, |c| {
            Ok(match Tile::from_char(c)? {
                tile if matches!(tile, Tile::Tree) => Some(tile),
                _ => None,
            })
        })?;
        Ok(Self { map })
    }

    fn part1(&self) -> String {
        // Okay, the maximum number of squares is (some stupid complex formula
        // from school that I don't remember and had to Google):
        // `(n * (n+1) * ((2*n)+1)) / 6`.
        //
        // But that includes 1x1 squares, which this puzzle doesn't allow, so subtract the total number of tiles:
        // `((n * (n+1) * ((2*n)+1)) / 6) - (n^2)`.
        // Therefore a solution that iterates over more than that many starting positions is inefficient.
        // I _think_ we should go over every square, and make sqaures. Meaning, iterate over each square and check
        // diagonals. Except not the last lines either horizontally or vertically, to avoid checking tiles that are
        // guaranteed to only be 1x1.

        let width = self.map.width();
        let height = self.map.height();
        let mut count = 0;
        // No, fuck that. Let's NOT iterate over EVERY square.
        // Don't bother checking squares that don't even start on a tree.
        let trees = self
            .map
            .iter()
            .filter(|(_position, tile)| matches!(tile, Tile::Tree))
            // Strip the last row/column off, because they cannot make squares larger than 1x1.
            .filter(|(position, _tile)| position.x < width && position.y < height);
        for (top_left, _tree) in trees {
            // Don't bother checking squares that don't have a tree in the upper-right corner.
            let trees_below = self
                .map
                // Work in columns instead of rows, because the BTreeMap orders by (x,y) meaning columns are contiguous
                // in memory (and grid can return a range instead of having to filter elements).
                .below(top_left)
                // Squares have equal sides, we can't go below the length we have left to the right of the starting position.
                .take_while(|(position, _)| position.y - top_left.y <= width - top_left.x);
            for (bottom_left, _tree) in trees_below {
                let size = bottom_left.y.saturating_sub(top_left.y);
                if let (Some(Tile::Tree), Some(Tile::Tree)) = (
                    self.map.get(&Position::new(top_left.x + size, top_left.y)),
                    self.map.get(&Position::new(bottom_left.x + size, bottom_left.y)),
                ) {
                    count += 1;
                }
            }
        }
        count.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use common::RawInput;
    use rstest::rstest;

    /// For example, each of these small maps contains one square:
    ///
    /// ```text
    /// #...#
    /// .....
    /// .....
    /// .....
    /// #...#
    /// ```
    ///
    /// ```text
    /// .#..#
    /// .....
    /// .....
    /// .#..#
    /// .....
    /// ```
    ///
    /// ```text
    /// .....
    /// .....
    /// .##..
    /// .##..
    /// .....
    /// ```
    ///
    /// ```text
    /// #.###
    /// .##.#
    /// ##.##
    /// .#.#.
    /// .##.#
    /// ```
    ///
    /// These maps each contain two squares:
    ///
    /// ```text
    /// #..#
    /// .##.
    /// .##.
    /// #..#
    /// ```
    ///
    /// ```text
    /// #...#
    /// .....
    /// ..#.#
    /// .....
    /// #.#.#
    /// ```
    ///
    /// ```text
    /// #...#..
    /// .......
    /// ..#...#
    /// .......
    /// #...#..
    /// .......
    /// ..#...#
    /// ```
    ///
    /// ```text
    /// .##..
    /// .##.#
    /// .....
    /// #.##.
    /// ..##.
    /// ```
    ///
    /// This map contains `5` squares (four small and one large):
    ///
    /// ```text
    /// #.#.#
    /// .....
    /// #.#.#
    /// .....
    /// #.#.#
    /// ```
    ///
    /// This map contains 30 squares:
    ///
    /// ```text
    /// #####
    /// #####
    /// #####
    /// #####
    /// #####
    /// ```
    #[rstest]
    #[case("#...#\n.....\n.....\n.....\n#...#", 1)]
    #[case(".#..#\n.....\n.....\n.#..#\n.....", 1)]
    #[case(".....\n.....\n.##..\n.##..\n.....", 1)]
    #[case("#.###\n.##.#\n##.##\n.#.#.\n.##.#", 1)]
    #[case("#..#\n.##.\n.##.\n#..#", 2)]
    #[case("#...#\n.....\n..#.#\n.....\n#.#.#", 2)]
    #[case("#...#..\n.......\n..#...#\n.......\n#...#..\n.......\n..#...#", 2)]
    #[case(".##..\n.##.#\n.....\n#.##.\n..##.", 2)]
    #[case("#.#.#\n.....\n#.#.#\n.....\n#.#.#", 5)]
    #[case("#####\n#####\n#####\n#####\n#####", 30)]
    fn test_part1(#[case] input: &str, #[case] expected: u16) {
        let solution = Day03::parse(RawInput::new(input)).unwrap();
        assert_eq!(expected.to_string().as_str(), solution.part1());
    }

    #[rstest]
    #[ignore]
    fn test_part2() {}
}
