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
        let new_value = match self {
            Button::Append(digit) => value * 10 + digit,
            Button::Multiply(digit) => value * digit,
            Button::Divide(digit) => value / digit,
            Button::Replace { from, to } => replace_digit(value, from, to),
            Button::Octal => octal_reading_of(value),
            Button::Backspace => value / 10,
        };

        Some(new_value).filter(|&value| fits_on_display(value))
    }
}

fn fits_on_display(value: u32) -> bool {
    const MAX_VALUE: u32 = 9999;

    value <= MAX_VALUE
}

/// `value` with every digit `from` swapped for `to`
fn replace_digit(value: u32, from: u32, to: u32) -> u32 {
    let replace = |digit| if digit == from { to } else { digit };

    from_digits(digits_from_lowest(value, 10).map(replace))
}

/// The octal digits of `value`, read as if they were a decimal number
fn octal_reading_of(value: u32) -> u32 {
    from_digits(digits_from_lowest(value, 8))
}

/// The digits of `value` in `radix`, least significant first
fn digits_from_lowest(value: u32, radix: u32) -> impl Iterator<Item = u32> {
    successors(Some(value), move |&remaining| {
        (remaining >= radix).then_some(remaining / radix)
    })
    .map(move |remaining| remaining % radix)
}

/// Builds a decimal number from digits, least significant first
fn from_digits(digits: impl Iterator<Item = u32>) -> u32 {
    let places = successors(Some(1), |place| Some(place * 10));

    digits.zip(places).map(|(digit, place)| digit * place).sum()
}

struct Keypad {
    buttons: Vec<Button>,
}

impl Keypad {
    fn parse(input: &str) -> Self {
        let buttons = input
            .split_whitespace()
            .map(|button| button.parse().unwrap())
            .collect();

        Self { buttons }
    }

    /// Every value one button press away from `value`
    fn presses(&self, value: u32) -> impl Iterator<Item = u32> {
        self.buttons
            .iter()
            .filter_map(move |button| button.press(value))
    }

    /// Every value that can be shown using at most `max_presses` presses
    fn values_within(&self, max_presses: u32) -> impl Iterator<Item = u32> {
        const ONE_PRESS: u32 = 1;

        dijkstra_reach(&0, |&value| {
            self.presses(value).map(|next| (next, ONE_PRESS))
        })
        .take_while(move |reached| reached.total_cost <= max_presses)
        .map(|reached| reached.node)
    }

    /// Every value that can ever be shown
    fn reachable_values(&self) -> impl Iterator<Item = u32> {
        bfs_reach(0, |&value| self.presses(value))
    }
}

pub fn part1(input: &str) -> u32 {
    const MAX_PRESSES: u32 = 3;

    Keypad::parse(input).values_within(MAX_PRESSES).sum()
}

pub fn part2(input: &str) -> u32 {
    Keypad::parse(input).reachable_values().sum()
}

aoc::main!(part1, part2);
