use super::{Button, Error};
use nom::branch::alt;
use nom::bytes::complete::tag;
use nom::character::complete::{char, multispace0, u16};
use nom::combinator::{all_consuming, verify};
use nom::error::ParseError;
use nom::multi::separated_list0;
use nom::sequence::delimited;
use nom::{Finish, IResult, Parser};

pub(crate) fn parse(input: &str) -> Result<Vec<Button>, Error> {
    all_consuming(trim(separated_list0(multispace0, button)))
        .parse(input)
        .finish()
        .map(|(_rest, buttons)| buttons)
        .map_err(|e| Error::Parse(e.input.to_string()))
}

fn trim<'a, P>(inner: P) -> impl Parser<&'a str, Output = P::Output, Error = P::Error>
where
    P: Parser<&'a str>,
    P::Error: ParseError<&'a str>,
{
    delimited(multispace0, inner, multispace0)
}

fn button(input: &str) -> IResult<&str, Button> {
    // Replace before Digit to prevent Digit failing on a `->`.
    delimited(char('['), alt((replace, digit, multiply, divide, octal, backspace)), char(']')).parse(input)
}

fn number(input: &str) -> IResult<&str, u16> {
    u16(input)
}

fn digit(input: &str) -> IResult<&str, Button> {
    verify(number, |n| *n < 10).map(|n| Button::Digit(n as u8)).parse(input)
}

fn multiply(input: &str) -> IResult<&str, Button> {
    (char('*'), number).map(|(_, n)| Button::Multiply(n)).parse(input)
}

fn divide(input: &str) -> IResult<&str, Button> {
    (char('/'), number).map(|(_, n)| Button::Divide(n)).parse(input)
}

fn replace(input: &str) -> IResult<&str, Button> {
    (number, tag("->"), number).map(|(a, _, b)| Button::Replace(a, b)).parse(input)
}

fn octal(input: &str) -> IResult<&str, Button> {
    tag("oct").map(|_| Button::Octal).parse(input)
}

fn backspace(input: &str) -> IResult<&str, Button> {
    tag("bksp").map(|_| Button::Backspace).parse(input)
}
