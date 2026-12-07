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

pub fn part2(input: &str) -> u64 {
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

aoc::main!(part1, part2);
