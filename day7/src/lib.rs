pub mod parse;

#[derive(Debug, PartialEq, Clone)]
pub enum Instruction {
    Location(String, i32, i32),
    Relative(String, String, i32, i32),
    Between(String, String, String),
}

impl Instruction {
    pub fn variable(&self) -> String {
        self.variable_str().to_string()
    }
    pub fn variable_str(&self) -> &str {
        match self {
            Instruction::Location(v, _, _) => v,
            Instruction::Relative(v, _, _, _) => v,
            Instruction::Between(v, _, _) => v,
        }
    }
}
