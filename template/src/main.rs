use anyhow::Result;

fn main() -> Result<()> {
    let data = std::fs::read_to_string(
        std::env::args()
            .nth(1)
            .ok_or_else(|| anyhow::anyhow!("Usage: prog <file>"))?,
    )?;

    part1()?;

    part2()?;

    Ok(())
}

fn part2() -> Result<()> {
    Ok(())
}

fn part1() -> Result<()> {
    Ok(())
}
