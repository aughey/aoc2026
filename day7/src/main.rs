use std::collections::HashMap;

use anyhow::Result;
use day7::Instruction;
use z3::ast::{Int, Real};

type Coord = (i32, i32);
type Instructions = HashMap<String, Instruction>;
type Scratch = HashMap<String, Coord>;

fn main() -> Result<()> {
    let data = std::fs::read_to_string(
        std::env::args()
            .nth(1)
            .ok_or_else(|| anyhow::anyhow!("Usage: prog <file>"))?,
    )?;

    let instructions_vec = data
        .lines()
        .map(day7::parse::parse_line)
        .map(|v| v.map(|inst| (inst.variable(), inst)))
        .collect::<Result<Vec<_>, _>>()?;

    let instructions = HashMap::from_iter(instructions_vec.iter().cloned());

    part1(&instructions)?;
    part2(instructions_vec.as_slice())?;

    Ok(())
}

fn part1(instructions: &Instructions) -> Result<()> {
    let shovel_inst = instructions
        .get("SHOVEL")
        .ok_or_else(|| anyhow::anyhow!("no shovel"))?;

    let answer = resolve(shovel_inst, instructions, &mut Scratch::new())?;

    println!("{answer:?}");

    Ok(())
}

fn part2(instructions: &[(String, Instruction)]) -> Result<()> {
    // Encode the instructions as solvers
    let solverx = z3::Solver::new();
    let solvery = z3::Solver::new();

    let mut variablesx = Variables::new();
    let mut variablesy = Variables::new();

    let mut get_xy = |key: &String| {
        let var_x = variablesx
            .entry(key.clone())
            .or_insert_with(|| Real::fresh_const(key));
        let var_y = variablesy
            .entry(key.clone())
            .or_insert_with(|| Real::fresh_const(key));
        (var_x.clone(), var_y.clone())
    };
    let real = |n: i32| Real::from_rational(i64::from(n), 1);

    for (var, inst) in instructions {
        let (var_x, var_y) = get_xy(var);

        match inst {
            Instruction::Location(_, x, y) => {
                solverx.assert(var_x.eq(real(*x)));
                solvery.assert(var_y.eq(real(*y)));
            }
            Instruction::Relative(_, other, dx, dy) => {
                let (other_x, other_y) = get_xy(other);
                solverx.assert(var_x.eq(other_x + real(*dx)));
                solvery.assert(var_y.eq(other_y + real(*dy)));
            }
            Instruction::Between(_, a, b) => {
                let (a_x, a_y) = get_xy(a);
                let (b_x, b_y) = get_xy(b);

                let two = Real::from_rational(2, 1);
                solverx.assert((two * var_x).eq(a_x + b_x));
                let two = Real::from_rational(2, 1);
                solvery.assert((two * var_y).eq(a_y + b_y));
            }
        }
    }

    let to_find = "X";

    let (answer_x, answer_y) = (
        variablesx
            .get(to_find)
            .ok_or_else(|| anyhow::anyhow!("no answer var"))?,
        variablesy
            .get(to_find)
            .ok_or_else(|| anyhow::anyhow!("no answer var"))?,
    );

    for (axis, solver, variable) in [("x", &solverx, answer_x), ("y", &solvery, answer_y)] {
        match solver.check() {
            z3::SatResult::Sat => {
                let model = solver.get_model().expect("missing model");
                println!("{axis}: {:?}", model.eval(variable, true));
            }
            z3::SatResult::Unsat => println!("{axis}: UNSAT"),
            z3::SatResult::Unknown => {
                println!("{axis}: UNKNOWN {:?}", solver.get_reason_unknown());
            }
        }
    }

    Ok(())
}

type Variables = HashMap<String, Real>;

fn resolve(
    inst: &Instruction,
    instructions: &Instructions,
    scratch: &mut Scratch,
) -> Result<Coord> {
    match inst {
        Instruction::Location(_, x, y) => Ok((*x, *y)),
        Instruction::Relative(_, other, dx, dy) => {
            let coord = get_scratch(other, instructions, scratch)?;
            Ok((coord.0 + dx, coord.1 + dy))
        }
        Instruction::Between(_, a, b) => {
            let coord_a = get_scratch(a, instructions, scratch)?;
            let coord_b = get_scratch(b, instructions, scratch)?;
            let x = (coord_a.0 + coord_b.0) / 2;
            let y = (coord_a.1 + coord_b.1) / 2;
            Ok((x, y))
        }
    }
}

fn get_scratch(var: &str, instructions: &Instructions, scratch: &mut Scratch) -> Result<Coord> {
    if let Some(coord) = scratch.get(var) {
        return Ok(*coord);
    }
    let inst = instructions
        .get(var)
        .ok_or_else(|| anyhow::anyhow!("No instruction for {var}"))?;
    let coord = resolve(inst, instructions, scratch)?;
    scratch.insert(var.to_string(), coord);
    Ok(coord)
}
