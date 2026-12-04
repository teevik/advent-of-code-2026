use std::{cell::RefCell, rc::Rc};

use itertools::Itertools;

fn fulfills(barcode: &[u8], print: &[u8]) -> bool {
    if print.is_empty() {
        return false;
    }

    barcode
        .into_iter()
        .zip(print.into_iter().cycle())
        .all(|(&barcode, &print)| barcode == print || barcode == b'?')
}

pub fn part1(input: &str) -> usize {
    dbg!(fulfills(b"o??v???y", b"ovyvo"));

    fn search(barcode: &[u8], solution_so_far: &mut Vec<u8>, results: &mut Vec<Vec<u8>>) {
        if fulfills(barcode, &solution_so_far) {
            results.push((*solution_so_far).clone())
        }

        if solution_so_far.len() == barcode.len() {
            return;
        }

        for &char in b"roygbv" {
            solution_so_far.push(char);
            search(barcode, solution_so_far, results);
            solution_so_far.pop();
        }
    }

    let mut instructions = 0;
    for barcode in input.lines().map(|l| l.as_bytes()) {
        // let barcode = b"rgbrgbrgbr";
        let mut solution = Vec::new();
        let mut results = Vec::new();
        search(barcode, &mut solution, &mut results);

        instructions += results
            .into_iter()
            .map(|solution| solution.len())
            .min()
            .unwrap();

        // println!("solutions for {}:", String::from_utf8_lossy(barcode));
        // for a in results {
        //     println!("\t{}", String::from_utf8(a).unwrap());
        // }
    }

    instructions
}

pub fn part2(input: &str) -> usize {
    fn search(barcode: &[u8], solution_so_far: &mut Vec<u8>, results: &mut Vec<Vec<u8>>) {
        if fulfills(barcode, &solution_so_far) {
            results.push((*solution_so_far).clone())
        }

        if solution_so_far.len() == barcode.len() {
            return;
        }

        for &char in b"roygbv" {
            solution_so_far.push(char);
            search(barcode, solution_so_far, results);
            solution_so_far.pop();
        }
    }

    let barcode = input.lines().join("");
    dbg!(&barcode);
    let barcode = barcode.as_bytes();

    let mut instructions = 0;

    // let barcode = b"rgbrgbrgbr";
    let mut solution = Vec::new();
    let mut results = Vec::new();
    search(barcode, &mut solution, &mut results);

    instructions += results
        .into_iter()
        .map(|solution| solution.len())
        .min()
        .unwrap();

    // println!("solutions for {}:", String::from_utf8_lossy(barcode));
    // for a in results {
    //     println!("\t{}", String::from_utf8(a).unwrap());
    // }

    instructions
}

aoc::main!(part1, part2);
