use anyhow::Result;
use day4::{Instruction, Instructions};

fn main() -> Result<()> {
    let data = std::fs::read_to_string(
        std::env::args()
            .nth(1)
            .ok_or_else(|| anyhow::anyhow!("Usage: prog <file>"))?,
    )?;

    let instructions = day4::parse_instructions_list(data.lines())?;

    part1(instructions.as_slice())?;
    part2(instructions.as_slice())?;

    Ok(())
}

fn part1(instructions: &[Instructions]) -> Result<()> {
    let mut sum = 0;
    for i in instructions {
        sum += part1_count(i)?;
    }
    println!("Sum: {sum}");
    Ok(())
}

fn part1_count(instructions: &Instructions) -> Result<usize> {
    let instructions = instructions.as_ref();

    //println!("Generating for: {instructions:?}");

    // Go from shortest to longest, and find the first that will work.
    let possible_instructions =
        (1..instructions.len() + 1).map(|len| instructions[0..len].to_vec());

    for mut to_try in possible_instructions {
        // This loop makes mods to to_try based on the compairson.
        loop {
            let res = compare(instructions, to_try.iter().cycle());

            if let Some(bad_index) = res {
                // We found an index in the instruction set that failed.

                // Get the instruction we failed on...
                let instruction = instructions
                    .get(bad_index)
                    .ok_or_else(|| anyhow::anyhow!("Exception: bad_index shoudl be accessible"))?;
                // And the index of the machine instruction that failed.
                let try_instruction = {
                    let try_index = bad_index % to_try.len();
                    to_try.get_mut(try_index).ok_or_else(|| {
                        anyhow::anyhow!("Exception: try index should be accessible)")
                    })?
                };

                //println!("Bad index: {bad_index}, try_index: {try_index}");

                // Compare these two instructions
                match (try_instruction.color(), instruction.color()) {
                    // If our machine instruction is a wildcard and the instruction is real,
                    // set our machine instruction to that instruction and try the loop again.
                    (None, Some(c)) => {
                        *try_instruction = (*c).into();
                    }
                    // A wildcard as our instruction isn't possible.
                    (_, None) => unreachable!(),
                    // Otherwise, we cannot use this and we need to try the next.
                    (Some(_), Some(_)) => {
                        //                        println!(" Cannot replace {try_index} with {c:?}.  Bailing");
                        break;
                    }
                }
            } else {
                //println!("Found!!");
                return Ok(to_try.len());
            }
        }
    }

    unreachable!()
}

fn compare<'a>(
    want: impl IntoIterator<Item = &'a Instruction>,
    generator: impl IntoIterator<Item = &'a Instruction>,
) -> Option<usize> {
    let want = want.into_iter();
    let zip = want.zip(generator.into_iter());

    for (index, (next_w, next_g)) in zip.enumerate() {
        match (next_w.color(), next_g.color()) {
            (None, _) => (),
            (Some(_), None) => return Some(index),
            (Some(c), Some(g)) => {
                if c != g {
                    return Some(index);
                }
            }
        }
    }

    None
}

fn part2(instructions: &[Instructions]) -> Result<()> {
    let instructions = instructions
        .into_iter()
        .flat_map(|i| i.as_ref().into_iter().cloned().collect::<Vec<_>>())
        .collect::<Vec<_>>();

    let instructions = Instructions::from(instructions);

    let instructions = [instructions];

    part1(&instructions)?;

    Ok(())
}
