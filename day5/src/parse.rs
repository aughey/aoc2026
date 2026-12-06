use crate::Button;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{char, space1, u32 as parse_u32},
    combinator::{all_consuming, map},
    multi::separated_list0,
    sequence::{delimited, preceded, separated_pair},
};

pub fn parse_buttons(input: &str) -> IResult<&str, Vec<Button>> {
    all_consuming(separated_list0(space1, parse_button)).parse(input)
}

fn parse_button(input: &str) -> IResult<&str, Button> {
    delimited(
        char('['),
        alt([
            multiply_button,
            divide_button,
            replace_button,
            oct_button,
            bksp_button,
            append_button,
        ]),
        char(']'),
    )
    .parse(input)
}

fn append_button(input: &str) -> IResult<&str, Button> {
    map(parse_u32, Button::Append).parse(input)
}

fn multiply_button(input: &str) -> IResult<&str, Button> {
    map(preceded(char('*'), parse_u32), Button::Multiply).parse(input)
}

fn divide_button(input: &str) -> IResult<&str, Button> {
    map(preceded(char('/'), parse_u32), Button::Divide).parse(input)
}

fn replace_button(input: &str) -> IResult<&str, Button> {
    map(separated_pair(parse_u32, tag("->"), parse_u32), |(a, b)| {
        Button::Replace(a, b)
    })
    .parse(input)
}

fn oct_button(input: &str) -> IResult<&str, Button> {
    map(tag("oct"), |_| Button::Oct).parse(input)
}

fn bksp_button(input: &str) -> IResult<&str, Button> {
    map(tag("bksp"), |_| Button::Bksp).parse(input)
}
