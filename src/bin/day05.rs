use std::collections::HashSet;

use itertools::Itertools;

#[derive(Debug, Clone, Copy)]
enum Button {
    Append(u32),
    Multiply(u32),
    Divide(u32),
    Replace { from: u32, to: u32 },
    Octal,
    Backspace,
}

#[derive(Debug, Clone, Copy)]
struct Display {
    value: u32,
}

impl Display {
    fn press_button(&mut self, button: Button) -> bool {
        let new_value = match button {
            Button::Append(digit) => self.value * 10 + digit,
            Button::Multiply(digit) => self.value * digit,
            Button::Divide(digit) => self.value / digit,
            Button::Replace { from, to } => {
                //                 let mut val = self.value;
                //
                //                 const TEN: u32 = 10;
                //
                //                 for i in 0.. {
                //                     let pos = val / TEN.pow(i);
                //                     let digit = pos % TEN;
                //
                //                     if digit == from {
                //                         val -= from * TEN.pow(i);
                //                         val += to * TEN.pow(i);
                //                     }
                //                 }
                //
                //                 val
                let from = char::from_digit(from, 10).unwrap();
                let to = char::from_digit(to, 10).unwrap();
                self.value
                    .to_string()
                    .replace(from, &to.to_string())
                    .parse()
                    .unwrap()
            }
            Button::Octal => format!("{:o}", self.value).parse().unwrap(),
            Button::Backspace => self.value / 10,
        };

        if new_value.to_string().len() <= 4 {
            self.value = new_value;

            true
        } else {
            false
        }
    }
}

pub fn part1(input: &str) -> u32 {
    let available_buttons = input
        .split_whitespace()
        .map(|button| {
            let button = &button[1..button.len() - 1];

            fn digit(i: u8) -> u32 {
                (i - b'0') as u32
            }

            match button.as_bytes() {
                &[a] => Button::Append(digit(a)),
                &[b'*', a] => Button::Multiply(digit(a)),
                &[b'/', a] => Button::Divide(digit(a)),
                &[a, b'-', b'>', b] => Button::Replace {
                    from: digit(a),
                    to: digit(b),
                },
                b"oct" => Button::Octal,
                b"bksp" => Button::Backspace,

                _ => unreachable!(),
            }
        })
        .collect_vec();

    let mut possible_results = HashSet::new();
    possible_results.insert(0);

    let mut display = Display { value: 0 };

    for &button1 in &available_buttons {
        let mut display = display;
        display.press_button(button1);
        possible_results.insert(display.value);

        for &button2 in &available_buttons {
            let mut display = display;
            display.press_button(button2);
            possible_results.insert(display.value);

            for &button3 in &available_buttons {
                let mut display = display;
                display.press_button(button3);
                possible_results.insert(display.value);
            }
        }
    }

    possible_results.into_iter().sum()
}

// [9] [*9] [/2] [1->9] [oct] [bksp]

pub fn part2(input: &str) -> u32 {
    let available_buttons = input
        .split_whitespace()
        .map(|button| {
            let button = &button[1..button.len() - 1];

            fn digit(i: u8) -> u32 {
                (i - b'0') as u32
            }

            match button.as_bytes() {
                &[a] => Button::Append(digit(a)),
                &[b'*', a] => Button::Multiply(digit(a)),
                &[b'/', a] => Button::Divide(digit(a)),
                &[a, b'-', b'>', b] => Button::Replace {
                    from: digit(a),
                    to: digit(b),
                },
                b"oct" => Button::Octal,
                b"bksp" => Button::Backspace,

                _ => unreachable!(),
            }
        })
        .collect_vec();

    let mut possible_results = HashSet::new();
    possible_results.insert(0);

    fn explore(
        display: Display,
        available_buttons: &[Button],
        possible_results: &mut HashSet<u32>,
    ) {
        for &button in available_buttons {
            let mut display = display;
            let had_effect = display.press_button(button);

            if had_effect {
                let is_new = possible_results.insert(display.value);
                if is_new {
                    explore(display, available_buttons, possible_results)
                }
            }
        }
    }

    explore(
        Display { value: 0 },
        &available_buttons,
        &mut possible_results,
    );

    possible_results.into_iter().sum()
}

aoc::main!(part1, part2);
