use anyhow::Result;

fn main() -> Result<()> {
    let _data = std::fs::read_to_string(
        std::env::args()
            .nth(1)
            .ok_or_else(|| anyhow::anyhow!("Usage: prog <file>"))?,
    )?;
    Ok(())
}
