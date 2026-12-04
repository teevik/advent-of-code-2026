use itertools::Itertools;

fn print_fits(barcode: &[u8], len: usize) -> bool {
    (0..len).all(|offset| {
        barcode[offset..]
            .iter()
            .step_by(len)
            .filter(|&&colour| colour != b'?')
            .all_equal()
    })
}

fn shortest_print(barcode: &[u8]) -> usize {
    (1..=barcode.len())
        .find(|&len| print_fits(barcode, len))
        .unwrap_or(barcode.len())
}

pub fn part1(input: &str) -> usize {
    input
        .lines()
        .map(|barcode| shortest_print(barcode.as_bytes()))
        .sum()
}

pub fn part2(input: &str) -> usize {
    let barcode = input.lines().join("");

    shortest_print(barcode.as_bytes())
}

aoc::main!(part1, part2);
