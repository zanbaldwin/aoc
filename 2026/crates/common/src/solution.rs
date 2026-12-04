use crate::Input;

pub trait Solution: Sized {
    type Error: std::error::Error;

    fn parse(input: impl Input) -> Result<Self, Self::Error>;

    fn part1(&self) -> String {
        unimplemented!("Part 1 not solved yet.");
    }

    fn part2(&self) -> String {
        unimplemented!("Part 2 not solved yet.")
    }
}
