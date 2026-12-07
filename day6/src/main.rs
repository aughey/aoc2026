use std::collections::{HashMap, HashSet};

use anyhow::Result;

type Connections = HashMap<u32, HashSet<u32>>;

trait ConOps {
    fn connections(&self, index: u32) -> impl Iterator<Item = u32>;
    fn walk_edge(&self, prev: u32, cur: u32) -> Vec<u32>;
    fn adjacent_edges(&self, cur: u32) -> impl Iterator<Item = u32>;
    fn is_edge(&self, cur: u32) -> bool;
    fn is_corner(&self, cur: u32) -> bool;
    fn next_edge(&self, prev: u32, cur: u32) -> Option<u32>;
    fn walk_under(&self, cur: u32, above: impl Iterator<Item = u32>) -> Result<Vec<u32>>;
}

impl ConOps for Connections {
    fn connections(&self, index: u32) -> impl Iterator<Item = u32> {
        self.get(&index)
            .into_iter()
            .flat_map(|cons| cons.into_iter().cloned())
    }
    fn next_edge(&self, prev: u32, cur: u32) -> Option<u32> {
        self.adjacent_edges(cur).find(|e| *e != prev)
    }
    fn walk_under(&self, cur: u32, above: impl Iterator<Item = u32>) -> Result<Vec<u32>> {
        let mut cur = cur;
        let mut res = Vec::new();

        res.push(cur);
        let mut above = above;
        let mut prev = above
            .next()
            .ok_or_else(|| anyhow::anyhow!("could not get prev"))?;

        loop {
            let Some(above_num) = above.next() else {
                return Ok(res);
            };
            //            println!("prev: {prev} cur: {cur} above: {above_num}");
            let next = self
                .connections(cur)
                .find(move |c| self.connections(*c).any(|o| o == above_num && *c != prev))
                .ok_or_else(|| anyhow::anyhow!("not found above"))?;
            res.push(next);
            prev = above_num;
            cur = next;
        }
    }
    fn walk_edge(&self, prev: u32, cur: u32) -> Vec<u32> {
        let mut prev = prev;
        let mut cur = cur;
        let mut res = Vec::new();

        res.push(prev);
        res.push(cur);
        loop {
            if let Some(next) = self.next_edge(prev, cur) {
                res.push(next);
                if self.is_corner(next) {
                    return res;
                }
                prev = cur;
                cur = next;
            } else {
                return res;
            }
        }
    }

    fn is_edge(&self, cur: u32) -> bool {
        self.get(&cur)
            .is_some_and(|cons| cons.len() == 3 || cons.len() == 2)
    }

    fn is_corner(&self, cur: u32) -> bool {
        self.get(&cur).is_some_and(|cons| cons.len() == 2)
    }

    fn adjacent_edges(&self, cur: u32) -> impl Iterator<Item = u32> {
        self.connections(cur).filter(|&c| self.is_edge(c))
    }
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

    let grid = part1(&connections)?;
    part2(&grid)?;

    Ok(())
}

struct Coord {
    swap_xy: bool,
    invert_x: bool,
}
impl Coord {
    fn get_grid(&self, grid: &Vec<Vec<u32>>, x: usize, y: usize) -> u32 {
        let (x, y) = self.transform(x, y, grid.len());
        grid[y][x]
    }
    fn transform(&self, mut x: usize, mut y: usize, len: usize) -> (usize, usize) {
        if self.swap_xy {
            std::mem::swap(&mut x, &mut y);
        }
        if self.invert_x {
            x = len - x;
        }

        (x, y)
    }
}

fn find_xy(grid: &Vec<Vec<u32>>, id: u32) -> Option<(usize, usize)> {
    for y in 0..grid.len() {
        let row = &grid[y];
        for x in 0..grid.len() {
            if row[x] == id {
                return Some((x, y));
            }
        }
    }
    None
}

fn part2(grid: &Vec<Vec<u32>>) -> Result<()> {
    // Generate permutations of the grid
    let grids = {
        let mut grids = Vec::new();
        grids.push(grid.clone());
        // Rotate around
        grids.push(flip_grid(grid, true, true));
        grids.push(flip_grid(grids.last().expect("grid"), true, true));
        grids.push(flip_grid(grids.last().expect("grid"), true, true));
        // Flip over
        grids.push(flip_grid(grid, false, true));
        // Rotate
        grids.push(flip_grid(grids.last().expect("grid"), true, true));
        grids.push(flip_grid(grids.last().expect("grid"), true, true));
        grids.push(flip_grid(grids.last().expect("grid"), true, true));
        grids
    };

    let tests = [(1u32, (47usize, 30usize)), (2, (29, 59)), (3, (56, 35))];

    println!("{} {}", grid.len(), grid[0].len());

    for grid in grids.iter() {
        if let Some(answer) = validate_grid(grid, &tests)? {
            println!("Found one!!  {answer:?}");
        }
    }

    Ok(())
}

fn validate_grid(
    grid: &Vec<Vec<u32>>,
    tests: &[(u32, (usize, usize))],
) -> Result<Option<(isize, isize)>> {
    let (test0_id, (test0_x0, test0_y0)) = tests[0];

    let point0 =
        find_xy(grid, test0_id).ok_or_else(|| anyhow::anyhow!("Must have point 0 {grid:?}"))?;

    let offset_x = test0_x0.cast_signed() - point0.0.cast_signed();
    let offset_y = test0_y0.cast_signed() - point0.1.cast_signed();

    for t in tests {
        let (id, (test_x, test_y)) = *t;
        let point =
            find_xy(grid, id).ok_or_else(|| anyhow::anyhow!("Couldn't find id {id} in grid"))?;
        let Some(point_x) = point.0.checked_add_signed(offset_x) else {
            return Ok(None);
        };
        let Some(point_y) = point.1.checked_add_signed(offset_y) else {
            return Ok(None);
        };

        if id == 1 {
            assert_eq!(test_x, point_x);
            assert_eq!(test_y, point_y);
        }

        if test_x != point_x || test_y != point_y {
            return Ok(None);
        }
    }

    let point2026 = find_xy(grid, 2026).ok_or_else(|| anyhow::anyhow!("couldn't find 2026"))?;
    let point2026 = (
        point2026.0.cast_signed() + offset_x,
        point2026.1.cast_signed() + offset_y,
    );

    Ok(Some(point2026))
}

fn part1(connections: &Connections) -> Result<Vec<Vec<u32>>> {
    let (corner, adj) = with_count(&connections, 2)
        .next()
        .ok_or_else(|| anyhow::anyhow!("No corner"))?;

    let mut adj = adj.into_iter();

    let right = *adj.next().ok_or_else(|| anyhow::anyhow!("No right"))?;
    let down = *adj.next().ok_or_else(|| anyhow::anyhow!("No right"))?;

    // Safety check
    adj.next()
        .is_none()
        .ok_or_else(|| anyhow::anyhow!("Corner had more than two edges"))?;

    let top_edge = connections.walk_edge(*corner, right);
    let left_edge = connections.walk_edge(*corner, down);

    let mut grid = Vec::new();
    grid.push(top_edge.clone());

    let mut top_edge = top_edge;
    for left in left_edge.iter().skip(1) {
        let line = connections.walk_under(*left, top_edge.into_iter())?;
        grid.push(line.clone());
        top_edge = line;
    }

    let center = &grid[(grid.len()) / 2];
    let center = center[(center.len()) / 2];

    println!("center: {center}");

    Ok(grid)
}

fn with_count(
    connections: &Connections,
    count: usize,
) -> impl Iterator<Item = (&u32, &HashSet<u32>)> {
    connections.iter().filter(move |(_key, c)| c.len() == count)
}

// true, true will rotate 90 degrees
fn flip_grid(grid: &Vec<Vec<u32>>, flip_xy: bool, invert_y: bool) -> Vec<Vec<u32>> {
    let len = grid.len();
    let mut new_grid = Vec::new();

    for y in 0..len {
        let mut new_row = Vec::new();
        for mut x in 0..len {
            let mut y = y.clone();
            if flip_xy {
                std::mem::swap(&mut x, &mut y);
            }
            if invert_y {
                y = len - y - 1;
            }
            new_row.push(grid[y][x]);
        }
        new_grid.push(new_row);
    }

    new_grid
}
