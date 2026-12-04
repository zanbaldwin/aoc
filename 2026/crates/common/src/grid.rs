use std::collections::btree_map::{IntoIter, Iter, IterMut};
use std::{collections::BTreeMap, fmt::Display};

use crate::Input;

/// One-based positioning
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Position {
    pub x: usize,
    pub y: usize,
}
impl Position {
    pub fn new(x: usize, y: usize) -> Self {
        Self { x, y }
    }

    /// Create from zero-based indexing (eg, enumerates).
    pub fn from_index(x: usize, y: usize) -> Self {
        Self::new(x + 1, y + 1)
    }

    fn adjacent(&self) -> Vec<Position> {
        [
            Position::new(self.x.saturating_sub(1), self.y.saturating_sub(1)),
            Position::new(self.x, self.y.saturating_sub(1)),
            Position::new(self.x.saturating_add(1), self.y.saturating_sub(1)),
            Position::new(self.x.saturating_sub(1), self.y),
            Position::new(self.x.saturating_add(1), self.y),
            Position::new(self.x.saturating_sub(1), self.y.saturating_add(1)),
            Position::new(self.x, self.y.saturating_add(1)),
            Position::new(self.x.saturating_add(1), self.y.saturating_add(1)),
        ]
        .into_iter()
        .filter(|p| p.x > 0 && p.y > 0)
        .collect()
    }
}
impl Display for Position {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({},{})", self.x, self.y)
    }
}
impl From<(usize, usize)> for Position {
    fn from((x, y): (usize, usize)) -> Self {
        Self { x, y }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Grid<T> {
    elements: BTreeMap<Position, T>,
    width: usize,
    height: usize,
}
impl<T> IntoIterator for Grid<T> {
    type Item = (Position, T);
    type IntoIter = IntoIter<Position, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.elements.into_iter()
    }
}
impl<'a, T> IntoIterator for &'a Grid<T> {
    type Item = (&'a Position, &'a T);
    type IntoIter = Iter<'a, Position, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.elements.iter()
    }
}
impl<'a, T> IntoIterator for &'a mut Grid<T> {
    type Item = (&'a Position, &'a mut T);
    type IntoIter = IterMut<'a, Position, T>;
    fn into_iter(self) -> Self::IntoIter {
        self.elements.iter_mut()
    }
}
impl<T> Grid<T> {
    pub fn iter(&self) -> Iter<'_, Position, T> {
        self.into_iter()
    }

    pub fn from_text<E, F>(input: &str, map: F) -> Result<Self, E>
    where
        F: Fn(char) -> Result<Option<T>, E>,
    {
        let input = input.trim_start();
        let height = input.lines().count();
        let width = input.lines().next().map_or(0, |line| line.chars().count());
        assert!(
            input.lines().all(|line| line.chars().count() == width),
            "All grid rows must be the same width ({width})"
        );
        let map = &map;
        let elements: Result<BTreeMap<Position, T>, E> = input
            .lines()
            .enumerate()
            .flat_map(|(y, line)| {
                line.chars().enumerate().filter_map(move |(x, symbol)| {
                    map(symbol).transpose().map(|result| result.map(|value| (Position::from_index(x, y), value)))
                })
            })
            .collect();
        elements.map(|e| Self::new(e, width, height))
    }

    pub fn from_input<E, F>(input: impl Input, map: F) -> Result<Self, E>
    where
        F: Fn(char) -> Result<Option<T>, E>,
    {
        Self::from_text(input.as_str(), map)
    }

    pub fn new(elements: BTreeMap<Position, T>, width: usize, height: usize) -> Self {
        let in_bounds = |p: &&Position| (1..=width).contains(&p.x) && (1..=height).contains(&p.y);
        debug_assert!(
            elements.keys().all(|p| in_bounds(&p)),
            "Position {} is outside the {width}x{height} grid",
            elements.keys().find(|p| !in_bounds(p)).unwrap()
        );
        Self { elements, width, height }
    }

    pub fn exists(&self, position: &Position) -> bool {
        self.elements.contains_key(position)
    }

    pub fn get(&self, position: &Position) -> Option<&T> {
        self.elements.get(position)
    }

    pub fn get_mut(&mut self, position: &Position) -> Option<&mut T> {
        self.elements.get_mut(position)
    }

    pub fn get_adjacent(&self, position: &Position) -> Vec<(Position, &T)> {
        position.adjacent().into_iter().filter_map(|p| self.get(&p).map(move |e| (p, e))).collect()
    }

    pub fn remove(&mut self, position: &Position) -> Option<T> {
        self.elements.remove(position)
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    pub fn row(&self, y: usize) -> impl DoubleEndedIterator<Item = (&Position, &T)> {
        self.row_between(y, 1..=self.width())
    }

    pub fn left_of(&self, position: &Position) -> impl DoubleEndedIterator<Item = (&Position, &T)> {
        self.row_between(position.y, 1..=position.x.saturating_sub(1))
    }

    pub fn right_of(&self, position: &Position) -> impl DoubleEndedIterator<Item = (&Position, &T)> {
        self.row_between(position.y, position.x + 1..=self.width())
    }

    fn row_between(
        &self,
        y: usize,
        xs: impl DoubleEndedIterator<Item = usize>,
    ) -> impl DoubleEndedIterator<Item = (&Position, &T)> {
        xs.filter_map(move |x| self.elements.get_key_value(&Position::new(x, y)))
    }

    pub fn column(&self, x: usize) -> impl DoubleEndedIterator<Item = (&Position, &T)> {
        self.elements.range(Position::new(x, 0)..Position::new(x + 1, 0))
    }

    pub fn above(&self, position: &Position) -> impl DoubleEndedIterator<Item = (&Position, &T)> {
        self.elements.range(Position::new(position.x, 0)..*position)
    }

    pub fn below(&self, position: &Position) -> impl DoubleEndedIterator<Item = (&Position, &T)> {
        self.elements.range(Position::new(position.x, position.y + 1)..Position::new(position.x + 1, 0))
    }
}

impl Grid<char> {
    pub fn from_chars(input: &str) -> Self {
        Self::from_text(input, |c| -> Result<Option<char>, ()> { Ok(Some(c)) }).unwrap()
    }
}

#[cfg(test)]
mod test {
    use super::*;
    const TEST_INPUT: &str = r#"
abc
def
ghi
"#;

    fn construct() -> Grid<char> {
        Grid {
            elements: BTreeMap::from([
                (Position { x: 1, y: 1 }, 'a'),
                (Position { x: 2, y: 1 }, 'b'),
                (Position { x: 3, y: 1 }, 'c'),
                (Position { x: 1, y: 2 }, 'd'),
                (Position { x: 2, y: 2 }, 'e'),
                (Position { x: 3, y: 2 }, 'f'),
                (Position { x: 1, y: 3 }, 'g'),
                (Position { x: 2, y: 3 }, 'h'),
                (Position { x: 3, y: 3 }, 'i'),
            ]),
            width: 3,
            height: 3,
        }
    }

    #[test]
    fn test_from_input() {
        let grid: Grid<char> = Grid::from_chars(TEST_INPUT);
        assert_eq!(grid, construct());
    }
}
