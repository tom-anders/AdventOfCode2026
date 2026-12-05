#![feature(hash_set_entry)]

use std::{
    collections::{HashSet, hash_set::Entry},
    str::FromStr,
};

use aoc_derive::aoc_main;
use itertools::Itertools;
#[allow(unused_imports)]
use lazy_regex::regex;
#[allow(unused_imports)]
use utils::ParseInput;
use utils::*;

#[derive(Debug, PartialEq, Clone, Copy, derive_more::Display)]
enum Button {
    #[display("[{_0}]")]
    Append(usize),
    #[display("[*{_0}]")]
    Mult(usize),
    #[display("[/{_0}]")]
    Div(usize),
    #[display("[{old}->{new}]")]
    Replace { old: char, new: char },
    #[display("oct")]
    Oct,
    #[display("bksp")]
    Bksp,
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inner = &s[1..s.len() - 1];
        let first = inner.chars().nth(0).ok_or("Not enough chars")?;
        let second = inner.chars().nth(1).ok_or("Not enough chars");
        let last = inner.chars().last().ok_or("Not enough chars")?;
        match (inner, inner.len()) {
            ("oct", _) => Ok(Button::Oct),
            ("bksp", _) => Ok(Button::Bksp),
            (_, 1) => Ok(Button::Append(first.to_string().parse_usize())),
            (_, 2) => Ok(if first == '*' {
                Button::Mult(second?.to_string().parse_usize())
            } else {
                Button::Div(second?.to_string().parse_usize())
            }),
            (_, 4) => Ok(Button::Replace { old: first, new: last }),
            _ => Err(format!("Invalid button `{s}`")),
        }
    }
}

fn parse_buttons(b: &str) -> impl Iterator<Item = Button> + Clone + '_ {
    b.split_whitespace().map(|b| b.parse().unwrap())
}

#[derive(Debug, Default, Clone, PartialEq)]
struct Microwave {
    value: usize,
}

impl Microwave {
    fn new() -> Self {
        Self { value: 0 }
    }

    fn press_buttons(self, buttons: impl Iterator<Item = Button>) -> Self {
        buttons.into_iter().fold(self, |m, b| m.press(&b))
    }

    fn press(self, b: &Button) -> Self {
        let new_value = match b {
            Button::Append(c) => self.value * 10 + c,
            Button::Mult(c) => self.value * c,
            Button::Div(c) => self.value / c,
            Button::Replace { old, new } => self
                .value
                .to_string()
                .chars()
                .map(|c| if c == *old { *new } else { c })
                .collect_string()
                .parse_usize(),
            Button::Oct => format!("{:o}", self.value).parse_usize(),
            Button::Bksp => self.value / 10,
        };

        Self { value: if new_value > 9999 { self.value } else { new_value } }
    }
}

fn part1(buttons: &[Button]) -> usize {
    (1..=3)
        .flat_map(|n| std::iter::repeat_n(buttons.iter(), n).multi_cartesian_product())
        .map(|buttons| Microwave::new().press_buttons(buttons.into_iter().copied()).value)
        .unique()
        .sum()
}

fn part2_impl(
    buttons: &[Button],
    microwave: Microwave,
    press: &Button,
    visited: &mut HashSet<usize>,
) {
    let microwave = microwave.press(press);

    match visited.entry(microwave.value) {
        Entry::Occupied(_) => return,
        Entry::Vacant(entry) => entry.insert(),
    }

    for next_button in buttons {
        match (press, next_button) {
            (&Button::Append(_), &Button::Bksp) => continue,
            (&Button::Mult(m), Button::Div(d)) if m == *d => continue,
            (&Button::Replace { old, new }, Button::Replace { old: old2, new: new2 })
                if old == *new2 && new == *old2 =>
            {
                continue;
            }
            _ => (),
        }
        part2_impl(buttons, microwave.clone(), next_button, visited);
    }
}

fn part2(buttons: &[Button]) -> usize {
    let mut visited = HashSet::new();
    for button in buttons {
        part2_impl(buttons, Microwave::new(), button, &mut visited);
    }
    visited.iter().sum()
}

#[aoc_main]
fn solve(input: Input) -> impl Into<Solution> {
    let buttons = parse_buttons(input.as_str()).collect_vec();

    (part1(&buttons), part2(&buttons))
}

#[cfg(test)]
mod tests {
    use itertools::Itertools;

    use super::*;

    #[test]
    fn test_buttons() {
        use Button::*;
        assert_eq!(
            parse_buttons("[9] [*9] [/2] [1->9] [oct] [bksp]").collect_vec(),
            vec![Append(9), Mult(9), Div(2), Replace { old: '1', new: '9' }, Oct, Bksp]
        );

        assert_eq!(Microwave::new().press_buttons(parse_buttons("[9] [oct] [bksp]")).value, 1);

        assert_eq!(Microwave::new().press_buttons(parse_buttons("[9] [*9] [*9]")).value, 729);

        assert_eq!(
            [Append(9), Oct, Bksp].iter().fold(Microwave::new(), |m, b| m.press(b)),
            Microwave { value: 1 }
        );

        assert_eq!(Microwave { value: 8192 }.press(&Mult(2)).value, 8192);
        assert_eq!(Microwave { value: 8192 }.press(&Append(2)).value, 8192);
        assert_eq!(Microwave { value: 8192 }.press(&Oct).value, 8192);
    }

    #[test]
    fn test_examples() {
        use utils::assert_example;
        assert_example!("[9] [*9] [/2] [1->9] [oct] [bksp]", 4268, 35332647);
    }
}
