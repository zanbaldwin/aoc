use nom::{Parser, character::complete::multispace0, error::ParseError, sequence::delimited};

pub fn trim<'a, P>(inner: P) -> impl Parser<&'a str, Output = P::Output, Error = P::Error>
where
    P: Parser<&'a str>,
    P::Error: ParseError<&'a str>,
{
    delimited(multispace0, inner, multispace0)
}
