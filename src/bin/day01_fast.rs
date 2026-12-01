const SLOTS: usize = 1 << 10;
const ONE_COUNT: i16 = SLOTS as i16;

/// `b"123\n"` to 123
fn parse(&[a, b, c, _]: &[u8; 4]) -> u16 {
    let digit = |ascii: u8| (ascii - b'0') as u16;
    digit(a) * 100 + digit(b) * 10 + digit(c)
}

fn solve(input: &str, step: i16) -> u32 {
    let (lines, _) = input.as_bytes().as_chunks();
    let numbers: Vec<u16> = lines.iter().map(parse).collect();

    let mut keys: [u16; SLOTS] = std::array::from_fn(|number| number as u16);
    for number in numbers {
        let key = unsafe { keys.get_unchecked_mut(number as usize) };
        *key = key.wrapping_add_signed(step);
    }

    let mut product = 1;
    for _ in 0..3 {
        // Find highest key, calculate number based on it
        // key % SLOTS = number
        let number = keys.into_iter().fold(0, u16::max) as usize % SLOTS;

        keys[number] = 0;
        product *= number as u32;
    }
    product
}

pub fn part1(input: &str) -> u32 {
    solve(input, ONE_COUNT)
}

pub fn part2(input: &str) -> u32 {
    // Higher occurences get lower value
    solve(input, -ONE_COUNT)
}

aoc::main!(part1, part2);
