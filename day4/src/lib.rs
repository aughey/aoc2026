use anyhow::Result;

use std::str::FromStr;

#[derive(Debug, PartialEq, Copy, Clone)]
pub enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl Into<Instruction> for Color {
    fn into(self) -> Instruction {
        Instruction {
            instruction: Some(self),
        }
    }
}

#[derive(PartialEq, Clone)]
pub struct Instruction {
    instruction: Option<Color>,
}

impl std::fmt::Debug for Instruction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(&self.instruction, f)
    }
}

impl Instruction {
    pub fn color(&self) -> Option<&Color> {
        self.instruction.as_ref()
    }
}

impl FromStr for Instruction {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        let instruction = match s {
            "r" => Some(Color::R),
            "o" => Some(Color::O),
            "y" => Some(Color::Y),
            "g" => Some(Color::G),
            "b" => Some(Color::B),
            "v" => Some(Color::V),
            "?" => None,
            _ => anyhow::bail!("No tile matches {s}"),
        };
        Ok(Instruction { instruction })
    }
}

impl Instruction {
    pub fn none() -> Self {
        Instruction { instruction: None }
    }
}

pub fn parse_instructions_list<'a>(
    lines: impl IntoIterator<Item = &'a str>,
) -> Result<Vec<Instructions>> {
    lines
        .into_iter()
        .map(|l| Instructions::from_str(l))
        .collect()
}

#[derive(Debug, PartialEq, Clone)]
pub struct Instructions {
    instructions: Vec<Instruction>,
}

impl From<Vec<Instruction>> for Instructions {
    fn from(instructions: Vec<Instruction>) -> Self {
        Instructions { instructions }
    }
}

impl FromStr for Instructions {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        let mut buf = [0u8; 4];
        let instructions = s
            .chars()
            .map(move |c| Instruction::from_str(c.encode_utf8(&mut buf)))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Instructions { instructions })
    }
}

impl AsRef<[Instruction]> for &Instructions {
    fn as_ref(&self) -> &[Instruction] {
        self.instructions.as_ref()
    }
}
