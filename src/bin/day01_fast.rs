const ONE_COUNT: u16 = 1 << 10;
const SLOTS: usize = 1 << 10;

/// `b"123\n"` to 123
fn parse(&[a, b, c, _]: &[u8; 4]) -> u16 {
    let digit = |ascii: u8| (ascii - b'0') as u16;
    digit(a) * 100 + digit(b) * 10 + digit(c)
}

fn solve(input: &str, step: u16) -> u32 {
    let (lines, _) = input.as_bytes().as_chunks();
    let numbers: Vec<u16> = lines.iter().map(parse).collect();

    let mut keys: [u16; SLOTS] = std::array::from_fn(|number| number as u16);
    for number in numbers {
        let key = unsafe { keys.get_unchecked_mut(number as usize) };
        *key = key.wrapping_add(step);
    }

    let take_largest = |_| {
        // Find highest key, calculate number based on it
        // key % ONE_COUNT = number
        let number = keys.iter().copied().fold(0, u16::max) % ONE_COUNT;

        keys[number as usize] = 0;
        number as u32
    };
    (0..3).map(take_largest).product()
}

pub fn part1(input: &str) -> u32 {
    solve(input, ONE_COUNT)
}

pub fn part2(input: &str) -> u32 {
    // Higher occurences get lower value
    solve(input, ONE_COUNT.wrapping_neg())
}

aoc::main!(part1, part2);
