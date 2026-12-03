use std::collections::HashSet;

use itertools::Itertools;

#[derive(Debug, PartialEq, Eq, Hash)]
struct Square {
    x: usize,
    y: usize,
    size: usize,
}

pub fn part1(input: &str) -> usize {
    // let lines = input.lines();
    let width = input.lines().next().unwrap().len();

    dbg!(width);

    let grid = input.as_bytes().chunks(width + 1).collect_vec();
    let is_tree = |x: usize, y: usize| x < width && y < width && grid[y][x] == b'#';

    let mut squares = HashSet::new();

    for y in 0..grid.len() {
        for x in 0..width {
            if !is_tree(x, y) {
                continue;
            }

            for size in 1..width {
                if is_tree(x + size, y) && is_tree(x, y + size) && is_tree(x + size, y + size) {
                    squares.insert(Square { x, y, size });
                }
            }
        }
    }

    dbg!(&squares, squares.len());

    // let lines = lines.count();

    squares.len()
}

#[derive(Debug, PartialEq, Eq, Hash)]
struct Square2 {
    x: i32,
    y: i32,
    size: i32,
    rotation: i32,
}

pub fn part2(input: &str) -> usize {
    // let lines = input.lines();
    let width = input.lines().next().unwrap().len() as i32;

    dbg!(width);

    let grid = input.as_bytes().chunks(width as usize + 1).collect_vec();
    let is_tree = |x: i32, y: i32| {
        x >= 0 && y >= 0 && x < width && y < width && grid[y as usize][x as usize] == b'#'
    };

    let mut squares = HashSet::new();

    for y in 0..width {
        for x in 0..width {
            for size in 1..width {
                for rotation in 0..size {
                    if is_tree(x + rotation, y)
                        && is_tree(x + size, y + rotation)
                        && is_tree(x, y + size - rotation)
                        && is_tree(x + size - rotation, y + size)
                    {
                        squares.insert(Square2 {
                            x,
                            y,
                            size,
                            rotation,
                        });
                    }
                }
            }
        }
    }

    dbg!(&squares, squares.len());

    // let lines = lines.count();

    squares.len()
}

aoc::main!(part1, part2);
