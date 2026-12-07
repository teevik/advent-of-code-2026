use std::collections::HashMap;

use itertools::Itertools;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{alpha1, char, i32},
    sequence::separated_pair,
};
use vek::Vec2;
use z3::{Solver, ast::Real};

fn coordinate(input: &str) -> IResult<&str, Vec2<i32>> {
    separated_pair(i32, char(','), i32)
        .map(|(x, y)| Vec2::new(x, y))
        .parse(input)
}

#[derive(Debug, Clone, Copy)]
enum Instruction<'a> {
    At {
        coordinate: Vec2<i32>,
    },
    Offset {
        offset: Vec2<i32>,
        offset_from: &'a str,
    },
    Between(&'a str, &'a str),
}

pub fn part1(input: &str) -> String {
    let instructions = input
        .lines()
        .map(|line| {
            alt((
                (
                    //A is at 10606,13707
                    alpha1,
                    tag(" is at "),
                    coordinate,
                )
                    .map(|(location, _, coordinate)| (location, Instruction::At { coordinate })),
                (alpha1, tag(" is "), coordinate, tag(" from "), alpha1).map(
                    |(location, _, offset, _, offset_from)| {
                        (
                            location,
                            Instruction::Offset {
                                offset,
                                offset_from,
                            },
                        )
                    },
                ),
                (alpha1, tag(" is between "), alpha1, tag(" and "), alpha1)
                    .map(|(location, _, a, _, b)| (location, Instruction::Between(a, b))),
            ))
            .parse(line)
            .unwrap()
            .1
        })
        .collect::<HashMap<_, _>>();

    let mut found = HashMap::new();

    fn evaluate(
        location: &str,
        instructions: &HashMap<&str, Instruction>,
        found: &mut HashMap<&str, Vec2<i32>>,
    ) -> Vec2<i32> {
        if let Some(&coordinate) = found.get(&location) {
            return coordinate;
        }

        let instruction = *instructions.get(&location).unwrap();

        match instruction {
            Instruction::At { coordinate } => coordinate,
            Instruction::Offset {
                offset,
                offset_from,
            } => evaluate(offset_from, instructions, found) + offset,
            Instruction::Between(a, b) => {
                (evaluate(a, instructions, found) + evaluate(b, instructions, found)) / 2
            }
        }
    }

    let Vec2 { x, y } = evaluate("SHOVEL", &instructions, &mut found);

    format!("{x},{y}")
}

pub fn part2(input: &str) -> String {
    let instructions = input
        .lines()
        .map(|line| {
            alt((
                (
                    //A is at 10606,13707
                    alpha1,
                    tag(" is at "),
                    coordinate,
                )
                    .map(|(location, _, coordinate)| (location, Instruction::At { coordinate })),
                (alpha1, tag(" is "), coordinate, tag(" from "), alpha1).map(
                    |(location, _, offset, _, offset_from)| {
                        (
                            location,
                            Instruction::Offset {
                                offset,
                                offset_from,
                            },
                        )
                    },
                ),
                (alpha1, tag(" is between "), alpha1, tag(" and "), alpha1)
                    .map(|(location, _, a, _, b)| (location, Instruction::Between(a, b))),
            ))
            .parse(line)
            .unwrap()
            .1
        })
        .collect_vec();

    let solve_for = |axis: usize| {
        let mut solver = Solver::new();

        for &(location, instruction) in &instructions {
            match instruction {
                Instruction::At { coordinate } => solver.assert(
                    Real::new_const(location).eq(Real::from_rational(coordinate[axis] as i64, 1)),
                ),

                Instruction::Offset {
                    offset,
                    offset_from,
                } => {
                    solver
                        .assert(Real::new_const(location).eq(Real::new_const(offset_from)
                            + Real::from_rational(offset[axis] as i64, 1)))
                }
                Instruction::Between(a, b) => solver.assert(
                    Real::new_const(a)
                        .eq(Real::from_rational(2, 1) * Real::new_const(location)
                            - Real::new_const(b)),
                ),
            }
        }

        let a = solver
            .into_solutions(Real::new_const("X"), false)
            .next()
            .unwrap();
        dbg!(a);
    };

    let x = solve_for(0);
    let y = solve_for(1);

    "".to_owned()

    //     let mut opposites = HashMap::new();
    //
    //     for (&location, instruction) in &instructions {
    //         match instruction {
    //             Instruction::At { coordinate } => {}
    //             Instruction::Offset {
    //                 offset,
    //                 offset_from,
    //             } => {}
    //             &Instruction::Between(a, b) => {
    //                 opposites.insert(a, (location, b));
    //                 opposites.insert(b, (location, a));
    //             }
    //         }
    //     }
    //
    //     // todo: opposite of offsets
    //
    //     let mut found = HashMap::new();
    //
    //     fn evaluate(
    //         location: &str,
    //         instructions: &HashMap<&str, Instruction>,
    //         opposites: &HashMap<&str, (&str, &str)>,
    //         found: &mut HashMap<&str, Vec2<i32>>,
    //     ) -> Vec2<i32> {
    //         if let Some(&coordinate) = found.get(&location) {
    //             return coordinate;
    //         }
    //
    //         dbg!(location);
    //         if let Some(&instruction) = instructions.get(&location) {
    //             match instruction {
    //                 Instruction::At { coordinate } => coordinate,
    //                 Instruction::Offset {
    //                     offset,
    //                     offset_from,
    //                 } => evaluate(offset_from, instructions, opposites, found) + offset,
    //                 Instruction::Between(a, b) => {
    //                     (evaluate(a, instructions, opposites, found)
    //                         + evaluate(b, instructions, opposites, found))
    //                         / 2
    //                 }
    //             }
    //         } else {
    //             // extrapolate from midpoint and other side
    //
    //             let &(mid, other) = opposites.get(&location).unwrap();
    //             // a = 2*location - b
    //             // b = 2*location - a
    //
    //             2 * evaluate(mid, instructions, opposites, found)
    //                 - evaluate(other, instructions, opposites, found)
    //         }
    //     }
    //
    //     let Vec2 { x, y } = evaluate("X", &instructions, &opposites, &mut found);
    //
    //     format!("{x},{y}")
}

aoc::main!(part1, part2);
