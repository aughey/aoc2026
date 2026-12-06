use std::collections::{HashMap, HashSet};

use anyhow::Result;

type Connections = HashMap<u32, HashSet<u32>>;

trait ConOps {
    fn connections(&self, index: u32) -> impl Iterator<Item = u32>;
    fn walk_edge(&self, prev: u32, cur: u32) -> impl Iterator<Item = u32>;
}

impl ConOps for Connections {
    fn connections(&self, index: u32) -> impl Iterator<Item = u32> {
        self.get(&index)
            .into_iter()
            .flat_map(|cons| cons.into_iter().cloned())
    }
    fn walk_edge(&self, prev: u32, cur: u32) -> impl Iterator<Item = u32> {}
}

fn main() -> Result<()> {
    let data = std::fs::read_to_string(
        std::env::args()
            .nth(1)
            .ok_or_else(|| anyhow::anyhow!("Usage: prog <file>"))?,
    )?;

    let mut connections: Connections = HashMap::new();

    let lines = data.lines();
    for l in lines {
        let (light, rest) = l
            .split_once('-')
            .ok_or_else(|| anyhow::anyhow!("bad line {l}"))?;
        let light: u32 = light.parse()?;
        let rest = rest.split(',').map(|r| r.parse::<u32>());

        for other in rest {
            let other = other?;
            let c = connections.entry(light).or_default();
            c.insert(other);
            let c = connections.entry(other).or_default();
            c.insert(light);
        }
    }

    part1(&connections)?;

    Ok(())
}

fn part1(connections: &Connections) -> Result<()> {
    let (corner, adj) = with_count(&connections, 2)
        .next()
        .ok_or_else(|| anyhow::anyhow!("No corner"))?;

    println!("corner: {:?}", corner);

    let mut adj = adj.into_iter();

    let right = *adj.next().ok_or_else(|| anyhow::anyhow!("No right"))?;
    let down = *adj.next().ok_or_else(|| anyhow::anyhow!("No right"))?;

    // Safety check
    adj.next()
        .is_none()
        .ok_or_else(|| anyhow::anyhow!("Corner had more than two edges"))?;

    let top_edge = connections.walk_edge(corner, right);

    Ok(())
}

fn with_count(
    connections: &Connections,
    count: usize,
) -> impl Iterator<Item = (&u32, &HashSet<u32>)> {
    connections.iter().filter(move |(_key, c)| c.len() == count)
}
