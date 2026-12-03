use itertools::Itertools;

const TRACK: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];
const PART2_ORDER: &str = "rvbgyo";

fn distance(waypoints: impl IntoIterator<Item = char>) -> usize {
    let mut pos = 0;

    for waypoint in waypoints {
        pos += 1;
        while TRACK[pos % TRACK.len()] != waypoint {
            pos += 1;
        }
    }

    pos
}

pub fn part1(input: &str) -> usize {
    distance(input.trim().chars())
}

pub fn part2(input: &str) -> usize {
    let mut waypoints = input.trim().chars().collect_vec();
    waypoints.sort_unstable_by_key(|&c| PART2_ORDER.find(c).unwrap());

    distance(waypoints)
}

aoc::main!(part1, part2);
