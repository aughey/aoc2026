use anyhow::Result;
use nom::{
    IResult, Parser as _,
    branch::alt,
    bytes::complete::tag,
    character::complete::{alpha1, char},
    combinator::map,
    sequence::{preceded, separated_pair, terminated},
};

use crate::Instruction;

pub fn parse_line(line: &str) -> Result<Instruction> {
    let (rest, var) = terminated(alpha1, tag(" is "))
        .parse(line)
        .map_err(|e: nom::Err<nom::error::Error<&str>>| anyhow::anyhow!("Bad parse 1! {e}"))?;

    let (rest, instruction) =
        parse_instruction(var, rest).map_err(|e| anyhow::anyhow!("Bad parse 2! {e}"))?;

    if !rest.is_empty() {
        anyhow::bail!("Extra data at the end of the line: {line}");
    }

    Ok(instruction)
}

pub fn parse_instruction<'a>(var: &str, input: &'a str) -> IResult<&'a str, Instruction> {
    alt((
        |input| parse_location(var, input),
        |input| parse_relative(var, input),
        |input| parse_between(var, input),
    ))
    .parse(input)
}

pub fn parse_location<'a>(var: &str, input: &'a str) -> IResult<&'a str, Instruction> {
    map(
        preceded(
            tag("at "),
            separated_pair(
                nom::character::complete::i32,
                char(','),
                nom::character::complete::i32,
            ),
        ),
        |(x, y)| Instruction::Location(var.to_string(), x, y),
    )
    .parse(input)
}

pub fn parse_between<'a>(var: &str, input: &'a str) -> IResult<&'a str, Instruction> {
    map(
        preceded(
            tag("between "),
            separated_pair(alpha1, tag(" and "), alpha1),
        ),
        |(var1, var2): (&str, &str)| {
            Instruction::Between(var.to_string(), var1.to_string(), var2.to_string())
        },
    )
    .parse(input)
}

pub fn parse_relative<'a>(var: &str, input: &'a str) -> IResult<&'a str, Instruction> {
    map(
        separated_pair(
            separated_pair(
                nom::character::complete::i32,
                char(','),
                nom::character::complete::i32,
            ),
            tag(" from "),
            alpha1,
        ),
        |((x, y), other): ((i32, i32), &str)| {
            Instruction::Relative(var.to_string(), other.to_string(), x, y)
        },
    )
    .parse(input)
}
