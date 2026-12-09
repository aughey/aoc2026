use std::str::FromStr;

#[derive(Debug)]
pub struct Config {
    pub seed: String,
    pub start: usize,
    pub length: usize,
}

impl FromStr for Config {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        let mut s = s.lines();
        let seed = s.next().ok_or_else(|| anyhow::anyhow!("No seed"))?;
        let (_, seed) = seed
            .split_once(": ")
            .ok_or_else(|| anyhow::anyhow!("Bad seed: {seed}"))?;
        let seed = seed.to_string();

        let start = s.next().ok_or_else(|| anyhow::anyhow!("No start"))?;
        let (_, start) = start
            .split_once(": ")
            .ok_or_else(|| anyhow::anyhow!("Bad start: {start}"))?;
        let start = start.parse()?;

        let length = s.next().ok_or_else(|| anyhow::anyhow!("No length"))?;
        let (_, length) = length
            .split_once(": ")
            .ok_or_else(|| anyhow::anyhow!("Bad length: {length}"))?;
        let length = length.parse()?;

        Ok(Config {
            seed,
            start,
            length,
        })
    }
}

impl Config {
    pub fn password(&self, offset: usize) -> String {
        let mut output = self.seed.chars().collect::<Vec<char>>();

        let step = 1usize..;
        for step in step {
            let start = step;
            let end = step + step;

            let backwards = start..end;

            for b in backwards.rev() {
                let b = b - 1;
                let out = output[b];
                output.push(out);
                if output.len() == self.length + self.start + offset {
                    let output =
                        &output[(self.start + offset - 1)..(self.start + offset - 1 + self.length)];

                    return output.iter().collect();
                }
            }
        }
        output.iter().collect()
    }
    pub fn password2(&self, offset: usize) -> String {
        // start is 1 index, use 0
        let start = self.start - 1 + offset;

        let mut password = Vec::new();
        let seed = self.seed.chars().collect::<Vec<_>>();

        for index in start..(start + self.length) {
            password.push(seed[self.big_index_to_original_index(index)]);
        }

        password.iter().collect()
    }
    fn big_index_to_original_index(&self, index: usize) -> usize {
        let mut index = index;

        loop {
            if index < self.seed.len() {
                break;
            }
            let step = self.index_to_step(index);
            let previous_step_length = self.step_length(step - 1);
            let offset_in_step = index - previous_step_length;
            let step_originating_index = step - 1;
            let originating_index = step_originating_index + ((step - 1) - offset_in_step);
            index = originating_index;
        }
        index
    }
    fn step_length(&self, step: usize) -> usize {
        self.seed.len() + (step * (step + 1)) / 2
    }
    fn index_to_step(&self, index: usize) -> usize {
        for step in 0.. {
            let len = self.step_length(step);
            if index < len {
                return step;
            }
        }
        unreachable!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_index_to_step() {
        let config = Config {
            seed: "abcde".to_string(),
            start: 60,
            length: 8,
        };
        for i in 0..5 {
            assert_eq!(config.index_to_step(i), 0, "{i}");
        }
        for i in 5..6 {
            assert_eq!(config.index_to_step(i), 1, "{i}");
        }
        for i in 6..8 {
            assert_eq!(config.index_to_step(i), 2, "{i}");
        }
        for i in 8..11 {
            assert_eq!(config.index_to_step(i), 3, "{i}");
        }
        for i in 11..15 {
            assert_eq!(config.index_to_step(i), 4, "{i}");
        }
        for i in 15..20 {
            assert_eq!(config.index_to_step(i), 5, "{i}");
        }
        for i in 20..26 {
            assert_eq!(config.index_to_step(i), 6, "{i}");
        }
    }
}
