use common::parser::trim;
use nom::branch::alt;
use nom::bytes::complete::{tag, take_while1};
use nom::character::complete::newline;
use nom::character::complete::{i32, u32};
use nom::combinator::all_consuming;
use nom::multi::separated_list0;
use nom::{Finish, IResult, Parser};

use crate::{Error, Instruction};

pub(crate) fn parse(input: &str) -> Result<Vec<(String, Instruction)>, Error> {
    all_consuming(trim(separated_list0(newline, instruction)))
        .parse(input)
        .finish()
        .map(|(_rest, instructions)| instructions)
        .map_err(|e| Error::Parse(e.input.to_string()))
}

fn instruction(input: &str) -> IResult<&str, (String, Instruction)> {
    alt((between, at, shift)).parse(input)
}

fn between(input: &str) -> IResult<&str, (String, Instruction)> {
    (location, tag(" is between "), location, tag(" and "), location)
        .map(|(location, _, a, _, b)| (location.to_string(), Instruction::Between(a.to_string(), b.to_string())))
        .parse(input)
}

fn at(input: &str) -> IResult<&str, (String, Instruction)> {
    (location, tag(" is at "), coordinate)
        .map(|(location, _, coords)| (location.to_string(), Instruction::At(coords.into())))
        .parse(input)
}

fn shift(input: &str) -> IResult<&str, (String, Instruction)> {
    (location, tag(" is "), shifted, tag(" from "), location)
        .map(|(location, _, (x, y), _, from)| (location.to_string(), Instruction::Shift(from.to_string(), x, y)))
        .parse(input)
}

fn location(input: &str) -> IResult<&str, String> {
    take_while1(|c: char| c.is_ascii_uppercase()).map(|location: &str| location.to_string()).parse(input)
}
fn coordinate(input: &str) -> IResult<&str, (u32, u32)> {
    (u32, tag(","), u32).map(|(x, _, y)| (x, y)).parse(input)
}
fn shifted(input: &str) -> IResult<&str, (i32, i32)> {
    (i32, tag(","), i32).map(|(x, _, y)| (x, y)).parse(input)
}
