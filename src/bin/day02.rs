use itertools::Itertools;

struct Counter {
    value: usize,
}

impl Counter {
    fn peek(&self) -> char {
        match self.value % 6 {
            0 => 'r',
            1 => 'o',
            2 => 'y',
            3 => 'g',
            4 => 'b',
            5 => 'v',
            _ => unreachable!(),
        }
    }

    fn next(&mut self) {
        self.value += 1;
    }
}

fn distance(input: impl IntoIterator<Item = char>) -> usize {
    let mut pos = Counter { value: 0 };

    for waypoint in input {
        pos.next();
        while pos.peek() != waypoint {
            pos.next();
        }
    }

    pos.value
}

pub fn part1(input: &str) -> usize {
    distance(input.trim().chars())
}

pub fn part2(input: &str) -> usize {
    let mut program = input.trim().chars().collect_vec();

    fn key(checkpoint: char) -> u8 {
        match checkpoint {
            'r' => 0,
            'v' => 1,
            'b' => 2,
            'g' => 3,
            'y' => 4,
            'o' => 5,
            _ => unreachable!(),
        }
    }

    program.sort_unstable_by(|&a, &b| key(a).cmp(&key(b)));

    dbg!(&program);

    distance(program)
}

aoc::main!(part1, part2);
