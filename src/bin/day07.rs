use std::collections::HashMap;

use itertools::Itertools;
use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{alpha1, char, i32},
    sequence::{preceded, separated_pair},
};
use vek::Vec2;
use z3::{Solver, ast::Real};

#[derive(Debug, Clone, Copy)]
enum Instruction<'a> {
    /// `A is at 10606,13707`
    At(Vec2<i32>),
    /// `B is +17,-161 from A`
    Offset { offset: Vec2<i32>, from: &'a str },
    /// `D is between E and B`
    Between(&'a str, &'a str),
}

fn coordinate(input: &str) -> IResult<&str, Vec2<i32>> {
    separated_pair(i32, char(','), i32)
        .map(Vec2::from)
        .parse(input)
}

fn instruction(input: &str) -> IResult<&str, Instruction<'_>> {
    alt((
        preceded(tag("at "), coordinate).map(Instruction::At),
        preceded(
            tag("between "),
            separated_pair(alpha1, tag(" and "), alpha1),
        )
        .map(|(a, b)| Instruction::Between(a, b)),
        separated_pair(coordinate, tag(" from "), alpha1)
            .map(|(offset, from)| Instruction::Offset { offset, from }),
    ))
    .parse(input)
}

fn line(input: &str) -> IResult<&str, (&str, Instruction<'_>)> {
    separated_pair(alpha1, tag(" is "), instruction).parse(input)
}

fn parse(input: &str) -> impl Iterator<Item = (&str, Instruction<'_>)> {
    input
        .lines()
        .map(|l| line(l).expect("malformed instruction").1)
}

/// Resolves locations by following their instructions, memoizing as it goes.
struct Resolver<'a> {
    instructions: HashMap<&'a str, Instruction<'a>>,
    positions: HashMap<&'a str, Vec2<i32>>,
}

impl<'a> Resolver<'a> {
    fn position(&mut self, location: &'a str) -> Vec2<i32> {
        if let Some(&position) = self.positions.get(location) {
            return position;
        }

        let position = match self.instructions[location] {
            Instruction::At(position) => position,
            Instruction::Offset { offset, from } => self.position(from) + offset,
            Instruction::Between(a, b) => (self.position(a) + self.position(b)) / 2,
        };

        self.positions.insert(location, position);
        position
    }
}

pub fn part1(input: &str) -> String {
    let mut resolver = Resolver {
        instructions: parse(input).collect(),
        positions: HashMap::new(),
    };

    let Vec2 { x, y } = resolver.position("SHOVEL");
    format!("{x},{y}")
}

fn real(n: i32) -> Real {
    Real::from_rational(n.into(), 1)
}

/// Some locations are only known as the endpoint of a `between`, so instead of
/// following instructions forward we treat every instruction as an equation
/// and let z3 solve the system, one axis at a time. Midpoints can be
/// fractional, so this works over the reals.
pub fn part2(input: &str) -> String {
    let instructions = parse(input).collect_vec();

    let solve_axis = |axis: usize| {
        let solver = Solver::new();

        for &(location, instruction) in &instructions {
            let location = Real::new_const(location);

            solver.assert(match instruction {
                Instruction::At(position) => location.eq(real(position[axis])),
                Instruction::Offset { offset, from } => {
                    location.eq(Real::new_const(from) + real(offset[axis]))
                }
                Instruction::Between(a, b) => {
                    location.eq((Real::new_const(a) + Real::new_const(b)) / real(2))
                }
            });
        }

        let (numerator, denominator) = solver
            .check_and_get_model(Real::new_const("X"), false)
            .and_then(|x| x.as_rational())
            .expect("no solution for X");
        assert_eq!(denominator, 1, "X is not on an integer coordinate");
        numerator
    };

    format!("{},{}", solve_axis(0), solve_axis(1))
}

aoc::main!(part1, part2);
