use anyhow::Result;

fn main() -> Result<()> {
    let sample = std::fs::read_to_string(
        std::env::args()
            .nth(1)
            .ok_or_else(|| anyhow::anyhow!("Usage: prog <file>"))?,
    )?;

    let lines = sample.lines();
    let numbers = lines.map(|line| line.parse::<u32>());

    let numbers: Vec<_> = numbers.collect::<Result<_, _>>()?;

    part1(&numbers)?;
    part2(&numbers)?;

    Ok(())
}

fn sort_counts(numbers: &[u32]) -> Vec<(u32, u32)> {
    let mut count = std::collections::HashMap::new();
    for number in numbers {
        *count.entry(*number).or_insert(0) += 1;
    }

    // Convert to vec of tuples
    let mut counts = count.into_iter().collect::<Vec<_>>();
    counts.sort_by_key(|(_, count)| *count);

    counts
}

fn part1(counts: &[u32]) -> Result<()> {
    let counts = sort_counts(counts);

    let top_three = counts.into_iter().rev().take(3);

    let top_three_product: u32 = top_three.map(|(num, _)| num).product();

    println!("Top three product: {}", top_three_product);

    Ok(())
}

fn part2(counts: &[u32]) -> Result<()> {
    let counts = sort_counts(counts);

    let top_three = counts.into_iter().take(3);

    let top_three_product: u32 = top_three.map(|(num, _)| num).product();

    println!("Top three product: {}", top_three_product);

    Ok(())
}
