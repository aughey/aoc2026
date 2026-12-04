use anyhow::Result;
use itertools::Itertools;
use std::{collections::HashMap, hash::Hash, str::FromStr};

#[derive(Debug, PartialEq, Eq, Hash, Clone, Copy)]
enum Instruction {
    R,
    O,
    Y,
    G,
    B,
    V,
}
impl FromStr for Instruction {
    type Err = anyhow::Error;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "r" => Ok(Instruction::R),
            "o" => Ok(Instruction::O),
            "y" => Ok(Instruction::Y),
            "g" => Ok(Instruction::G),
            "b" => Ok(Instruction::B),
            "v" => Ok(Instruction::V),
            _ => Err(anyhow::anyhow!("Invalid instruction: {}", s)),
        }
    }
}

const ORDER: &[Instruction] = &[
    Instruction::R,
    Instruction::O,
    Instruction::Y,
    Instruction::G,
    Instruction::B,
    Instruction::V,
];

fn main() -> Result<()> {
    let data = std::fs::read_to_string(
        std::env::args()
            .nth(1)
            .ok_or_else(|| anyhow::anyhow!("Usage: prog <file>"))?,
    )?;

    let lines = data.lines();

    // Get all permutations of ORDER
    let ourselves = ORDER.into_iter().map(|i| [*i, *i]);

    let distances = ORDER
        .into_iter()
        .permutations(2)
        .map(|perm| [*perm[0], *perm[1]])
        .chain(ourselves)
        .map(|perm| ((perm[0], perm[1]), distance_between(perm[0], perm[1])))
        .collect::<HashMap<_, _>>();

    let instructions = lines
        .map(|line| {
            // We always start on red, so include that
            [Ok(Instruction::R)]
                .into_iter()
                .chain(line.chars().map(|c| c.to_string().parse::<Instruction>()))
                .collect::<Result<Vec<Instruction>>>()
        })
        .collect::<Result<Vec<_>>>()?;

    for i in instructions.iter() {
        part1(i, &distances)?;
    }

    for i in instructions.iter() {
        part2(i, &distances)?;
    }

    Ok(())
}

fn part2(
    instruction: &[Instruction],
    distances: &HashMap<(Instruction, Instruction), usize>,
) -> Result<()> {
    let mut instruction = instruction.into_iter();

    let mut possible = instruction
        .clone()
        .into_iter()
        .skip(1)
        .cloned()
        .collect::<Vec<_>>();

    let mut current_position = *instruction
        .next()
        .ok_or_else(|| anyhow::anyhow!("no start position"))?;

    let mut total = 0usize;
    for _next in instruction {
        let all_possible = possible.iter().map(|p| {
            let pair = (current_position, *p);
            let distance = distances.get(&pair).expect("dist");
            (pair, *distance)
        });
        // max distance index
        let max_index = all_possible
            .position_max_by_key(|key| key.1)
            .ok_or_else(|| anyhow::anyhow!("no max position"))?;

        let next_pos = possible[max_index];
        let distance = distance_between(current_position, next_pos);
        total = total
            .checked_add(distance)
            .ok_or_else(|| anyhow::anyhow!("overflow"))?;

        print!("{next_pos:?}");
        possible.remove(max_index);
        current_position = next_pos;
    }
    println!(": {total}");

    Ok(())
}

fn part1(
    instruction: &[Instruction],
    distances: &HashMap<(Instruction, Instruction), usize>,
) -> Result<()> {
    // Walk through the instructions pairwise index 0,1 1,2, 2,3 to the end
    let steps = instruction.windows(2);

    let mut total = 0usize;
    for s in steps {
        let i0 = s.get(0).expect("windows");
        let i1 = s.get(1).expect("windows");
        let distance = distances
            .get(&(*i0, *i1))
            .ok_or_else(|| anyhow::anyhow!("Failed to get distance for {i0:?}, {i1:?}"))?;

        total = total
            .checked_add(*distance)
            .ok_or_else(|| anyhow::anyhow!("add overflow"))?;
    }
    println!("{total}");

    Ok(())
}

fn distance_between(i0: Instruction, i1: Instruction) -> usize {
    let mut sequence = ORDER.into_iter().cycle();
    // Walk to the i0
    loop {
        let next = sequence.next().unwrap();
        if *next == i0 {
            break;
        }
    }

    // Count how many steps to i1
    let mut count = 0;
    loop {
        count += 1;
        let next = sequence.next().unwrap();
        if *next == i1 {
            break;
        }
    }

    count
}
