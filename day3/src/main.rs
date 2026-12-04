use std::str::FromStr;

use anyhow::Result;

#[derive(Debug, PartialEq, Copy, Clone)]
pub enum Tile {
    Tree,
    Dirt,
}

impl FromStr for Tile {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        match s {
            "#" => Ok(Tile::Tree),
            "." => Ok(Tile::Dirt),
            _ => anyhow::bail!("No tile matches {s}"),
        }
    }
}

pub struct Grid {
    grid: Vec<Vec<Tile>>,
}
impl Grid {
    pub fn width(&self) -> usize {
        self.grid.first().map(|r| r.len()).unwrap_or(0)
    }
    pub fn height(&self) -> usize {
        self.grid.len()
    }
    pub fn get_xy(&self, x: usize, y: usize) -> Option<&Tile> {
        self.grid.get(y).and_then(|r| r.get(x))
    }
    fn corners_from_0(width: usize, offset: usize) -> [(usize, usize); 4] {
        assert!(width > offset);
        [
            (offset, 0),
            (width, offset),
            (width - offset, width),
            (0, width - offset),
        ]
    }
    pub fn corners_from(
        &self,
        x: usize,
        y: usize,
        width: usize,
        offset: usize,
    ) -> Option<[&Tile; 4]> {
        let corners = Grid::corners_from_0(width, offset);

        let p0 = self.get_xy(x + corners[0].0, y + corners[0].1)?;
        let p1 = self.get_xy(x + corners[1].0, y + corners[1].1)?;
        let p2 = self.get_xy(x + corners[2].0, y + corners[2].1)?;
        let p3 = self.get_xy(x + corners[3].0, y + corners[3].1)?;

        Some([p0, p1, p2, p3])
    }
    pub fn search_iterator(&self) -> impl Iterator<Item = (usize, usize, usize)> {
        let w = self.width();
        let h = self.height();
        let xs = 0..w.saturating_sub(1);
        let ys = 0..h.saturating_sub(1);

        let xys = ys.flat_map(move |y| xs.clone().map(move |x| (x, y)));

        xys.flat_map(move |(x, y)| {
            let max_width = (w - x).min(h - y);
            let widths = 1..max_width;
            widths.map(move |w| (x, y, w))
        })
    }

    pub fn all_corners(&self) -> impl Iterator<Item = [&Tile; 4]> + '_ {
        self.search_iterator().map(|(x, y, w)| {
            self.corners_from(x, y, w, 0)
                .expect("Search iterators are now enclosed")
        })
    }
    pub fn all_corners_rotated(&self) -> impl Iterator<Item = [&Tile; 4]> + '_ {
        let search = self.search_iterator();
        let search_o = search.flat_map(|(x, y, w)| {
            // offsets go from 0 to w
            let offsets = 0..w;
            offsets.map(move |o| (x, y, w, o))
        });
        search_o.map(|(x, y, w, o)| {
            self.corners_from(x, y, w, o)
                .expect("Search iterators are now enclosed")
        })
    }
}

impl FromStr for Grid {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> std::prelude::v1::Result<Self, Self::Err> {
        let lines = s.lines();
        let mut buf = [0u8; 4];
        let grid = lines.map(move |l| {
            l.chars()
                .map(move |c| Tile::from_str(c.encode_utf8(&mut buf)))
                .collect::<Result<Vec<_>, _>>()
        });
        let grid = grid.collect::<Result<Vec<_>, _>>()?;
        Ok(Grid { grid })
    }
}

fn main() -> Result<()> {
    let data = std::fs::read_to_string(
        std::env::args()
            .nth(1)
            .ok_or_else(|| anyhow::anyhow!("Usage: prog <file>"))?,
    )?;

    let grid = Grid::from_str(data.as_ref())?;

    part1(&grid)?;

    part2(&grid)?;

    Ok(())
}

fn part2(grid: &Grid) -> Result<()> {
    let count = grid
        .all_corners_rotated()
        .filter(|c| c.into_iter().all(|tile| **tile == Tile::Tree))
        .count();
    println!("{count}");
    Ok(())
}

fn part1(grid: &Grid) -> Result<()> {
    let count = grid
        .all_corners()
        .filter(|c| c.into_iter().all(|tile| **tile == Tile::Tree))
        .count();
    println!("{count}");
    Ok(())
}
