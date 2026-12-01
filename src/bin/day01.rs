use itertools::Itertools;

fn parse(input: &str) -> impl Iterator<Item = u32> {
    input.lines().map(|l| l.parse().unwrap())
}

pub fn part1(input: &str) -> u32 {
    parse(input)
        .counts()
        .into_iter()
        .k_largest_by_key(3, |&(_, count)| count)
        .map(|(n, _)| n)
        .product()
}

pub fn part2(input: &str) -> u32 {
    parse(input)
        .counts()
        .into_iter()
        .k_smallest_by_key(3, |&(_, count)| count)
        .map(|(n, _)| n)
        .product()
}

aoc::main!(part1, part2);
