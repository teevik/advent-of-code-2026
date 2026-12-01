use itertools::Itertools;

pub fn part1(input: &str) -> u32 {
    input
        .lines()
        .map(|l| l.parse::<u32>().unwrap())
        .counts()
        .iter()
        .sorted_unstable_by_key(|a| a.1)
        .rev()
        .take(3)
        .map(|n| n.0)
        .product::<u32>()
}

pub fn part2(input: &str) -> u32 {
    input
        .lines()
        .map(|l| l.parse::<u32>().unwrap())
        .counts()
        .iter()
        .sorted_unstable_by_key(|a| a.1)
        .take(3)
        .map(|n| n.0)
        .product::<u32>()
}

aoc::main!(part1, part2);
