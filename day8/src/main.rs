use anyhow::Result;
use day8::Config;
use std::str::FromStr;

fn main() -> Result<()> {
    let data = std::fs::read_to_string(
        std::env::args()
            .nth(1)
            .ok_or_else(|| anyhow::anyhow!("Usage: prog <file>"))?,
    )?;

    let config = Config::from_str(data.as_str())?;

    println!("{}", config.password2(0));

    println!("{}", config.password2(100000000000000));

    Ok(())
}
