use std::iter::successors;

use parse_display::FromStr;
use pathfinding::prelude::{bfs_reach, dijkstra_reach};

#[derive(Debug, Clone, Copy, FromStr)]
enum Button {
    #[display("[{0}]")]
    Append(u32),
    #[display("[*{0}]")]
    Multiply(u32),
    #[display("[/{0}]")]
    Divide(u32),
    #[display("[{from}->{to}]")]
    Replace { from: u32, to: u32 },
    #[display("[oct]")]
    Octal,
    #[display("[bksp]")]
    Backspace,
}

impl Button {
    /// The value shown after pressing this button, or `None` if the result
    /// does not fit on the display
    fn press(self, value: u32) -> Option<u32> {
        const MAX_VALUE: u32 = 9999;

        let new_value = match self {
            Button::Append(digit) => value * 10 + digit,
            Button::Multiply(digit) => value * digit,
            Button::Divide(digit) => value / digit,
            Button::Replace { from, to } => {
                from_digits(digits(value, 10).map(|digit| if digit == from { to } else { digit }))
            }
            Button::Octal => from_digits(digits(value, 8)),
            Button::Backspace => value / 10,
        };

        (new_value <= MAX_VALUE).then_some(new_value)
    }
}

/// The digits of `value` in `radix`
fn digits(value: u32, radix: u32) -> impl Iterator<Item = u32> {
    successors(Some(value), move |&rest| {
        (rest >= radix).then_some(rest / radix)
    })
    .map(move |rest| rest % radix)
}

/// Builds a decimal number from digits
fn from_digits(digits: impl Iterator<Item = u32>) -> u32 {
    digits
        .zip(successors(Some(1), |place| Some(place * 10)))
        .map(|(digit, place)| digit * place)
        .sum()
}

fn parse(input: &str) -> Vec<Button> {
    input
        .split_whitespace()
        .map(|button| button.parse().unwrap())
        .collect()
}

/// Every value reachable from `value` with a single button press
fn presses(buttons: &[Button], value: u32) -> impl Iterator<Item = u32> {
    buttons.iter().filter_map(move |button| button.press(value))
}

pub fn part1(input: &str) -> u32 {
    const MAX_PRESSES: u32 = 3;

    let buttons = parse(input);

    dijkstra_reach(&0, |&value| {
        presses(&buttons, value).map(|new_value| (new_value, 1))
    })
    .take_while(|item| item.total_cost <= MAX_PRESSES)
    .map(|item| item.node)
    .sum()
}

pub fn part2(input: &str) -> u32 {
    let buttons = parse(input);

    bfs_reach(0, |&value| presses(&buttons, value)).sum()
}

aoc::main!(part1, part2);
