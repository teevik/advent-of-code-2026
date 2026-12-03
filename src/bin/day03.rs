use itertools::Itertools;

fn count_squares(input: &str, tilted: bool) -> usize {
    let grid = input.lines().map(|line| line.as_bytes()).collect_vec();
    let grid_size = grid.len();

    let is_tree = |x: usize, y: usize| grid[y][x] == b'#';

    let mut count = 0;

    for y in 0..grid_size {
        for x in 0..grid_size {
            for size in 1..grid_size - x.max(y) {
                let tilts = if tilted { 0..size } else { 0..1 };

                for tilt in tilts {
                    if is_tree(x + tilt, y)
                        && is_tree(x + size, y + tilt)
                        && is_tree(x + size - tilt, y + size)
                        && is_tree(x, y + size - tilt)
                    {
                        count += 1;
                    }
                }
            }
        }
    }

    count
}

pub fn part1(input: &str) -> usize {
    count_squares(input, false)
}

pub fn part2(input: &str) -> usize {
    count_squares(input, true)
}

aoc::main!(part1, part2);
