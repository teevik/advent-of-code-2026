use itertools::Itertools;

pub fn part1(input: &str) -> String {
    let [seed, start, length] = input
        .lines()
        .map(|line| line.split_once(": ").unwrap().1)
        .collect_array()
        .unwrap();

    let [start, length] = [start, length].map(|w| w.parse::<usize>().unwrap());

    let needed_length = start + length;

    let mut word = seed.as_bytes().to_vec();

    let mut n: usize = 0;
    while word.len() < needed_length {
        for i in (n..((n + 1) + n)).rev() {
            word.push(word[i]);
        }

        // dbg!(String::from_utf8_lossy(&word));

        n += 1;
    }

    let password = &word[start - 1..needed_length - 1];
    // println!("{}", String::from_utf8_lossy(password));

    // dbg!(seed);

    String::from_utf8(password.to_vec()).unwrap()
}

pub fn part2(input: &str) -> u64 {
    _ = input;
    0
}

aoc::main!(part1, part2);
