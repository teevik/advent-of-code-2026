use std::collections::{HashMap, HashSet};

use pathfinding::directed::bfs::bfs;

pub fn part1(input: &str) -> u32 {
    // For each with 4 neighbors, find shortest length to edge (3 neighbors)
    // the one with highest length is in center?
    let mut successors = HashMap::<u32, HashSet<u32>>::new();

    for line in input.lines() {
        let (from, to) = line.split_once('-').unwrap();

        let from = from.parse::<u32>().unwrap();
        let to = to.split(',').map(|to| to.parse::<u32>().unwrap());

        for to in to {
            successors.entry(from).or_default().insert(to);
            successors.entry(to).or_default().insert(from);
        }
    }

    let mut max_distance = (0, 0);

    for (&id, _node) in successors.iter().filter(|(_id, node)| node.len() == 4) {
        let distance = bfs(
            &id,
            |id| successors.get(id).unwrap().clone(),
            |id| successors.get(id).unwrap().iter().len() < 4,
        )
        .unwrap()
        .len();

        if distance > max_distance.1 {
            max_distance = (id, distance);
        }
    }

    max_distance.0
}

pub fn part2(input: &str) -> u64 {
    _ = input;
    0
}

aoc::main!(part1, part2);
