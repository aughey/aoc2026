use std::collections::HashSet;

use anyhow::Result;
use day5::{Button, Compute};

fn main() -> Result<()> {
    let data = std::fs::read_to_string(
        std::env::args()
            .nth(1)
            .ok_or_else(|| anyhow::anyhow!("Usage: prog <file>"))?,
    )?;

    let (_, data) = day5::parse::parse_buttons(data.as_str())
        .map_err(|err| anyhow::anyhow!("Parse error: {err}"))?;

    part1(&data)?;
    part2(&data)?;

    Ok(())
}

fn part1(buttons: &[Button]) -> Result<()> {
    let mut state = Part1State::default();

    part1_recurse(0, buttons, &mut state, 3)?;

    let res: u32 = state.results.into_iter().sum();

    println!("Part 1: {res}");

    Ok(())
}

#[derive(Default, Debug)]
struct Part1State {
    results: HashSet<u32>,
}

fn part1_recurse(
    value: u32,
    buttons: impl IntoIterator<Item = impl Compute> + Clone,
    state: &mut Part1State,
    level: u32,
) -> Result<()> {
    if level == 0 {
        state.results.insert(value);
        return Ok(());
    }

    for b in buttons.clone() {
        let value = b.process(value)?;
        part1_recurse(value, buttons.clone(), state, level - 1)?;
    }

    Ok(())
}

fn part2_recurse<I, C>(value: u32, buttons: I, state: &mut Part1State) -> Result<()>
where
    I: Iterator<Item = C> + Clone,
    C: Compute,
{
    let mut stack: Vec<(I, u32)> = Vec::new();

    let mut cur_buttons = buttons.clone();
    let mut cur_value = value;

    loop {
        let b = cur_buttons.next();
        if let Some(b) = b {
            let new_value = b.process(cur_value)?;
            if new_value <= 9999 {
                if state.results.insert(new_value) == true {
                    stack.push((cur_buttons, cur_value));
                    cur_value = new_value;
                    cur_buttons = buttons.clone();
                }
            }
        } else {
            if let Some((i, v)) = stack.pop() {
                cur_buttons = i;
                cur_value = v;
            } else {
                break;
            }
        }
    }

    Ok(())
}

fn part2(buttons: &[Button]) -> Result<()> {
    let mut state = Part1State::default();

    part2_recurse(0, buttons.into_iter(), &mut state)?;

    let res: u32 = state.results.into_iter().sum();

    println!("Part 2: {res}");

    Ok(())
}
