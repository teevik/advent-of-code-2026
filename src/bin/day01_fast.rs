use itertools::Itertools;

fn counts(input: &str) -> [u16; 1000] {
    let mut counts = [0; 1000];

    let chunks = unsafe { input.as_bytes().as_chunks_unchecked::<4>() };

    for &[a, b, c, _] in chunks {
        let index = (a - b'0') as usize * 100 + (b - b'0') as usize * 10 + (c - b'0') as usize;
        counts[index] += 1;
    }

    counts
}

fn present(counts: &[u16; 1000]) -> impl Iterator<Item = (u32, u16)> {
    (0..).zip(counts.iter().copied()).filter(|&(_, c)| c > 0)
}

pub fn part1(input: &str) -> u32 {
    present(&counts(input))
        .k_largest_by_key(3, |&(_, count)| count)
        .map(|(n, _)| n)
        .product()
}

pub fn part2(input: &str) -> u32 {
    present(&counts(input))
        .k_smallest_by_key(3, |&(_, count)| count)
        .map(|(n, _)| n)
        .product()
}

aoc::main!(part1, part2);
