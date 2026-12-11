use std::{collections::HashMap, ops::RangeInclusive};

use aoc_derive::aoc_main;
use derive_more::{Deref, DerefMut};
use itertools::Itertools;
#[allow(unused_imports)]
use lazy_regex::regex;
use parse_display::FromStr;
#[allow(unused_imports)]
use utils::ParseInput;
use utils::*;

#[derive(Debug, FromStr, Clone, Copy)]
enum Condition {
    #[display("acc < {0}")]
    Lt(i64),
    #[display("acc > {0}")]
    Gt(i64),
}

#[derive(Debug, Clone, Copy, FromStr, PartialEq, PartialOrd)]
enum Action {
    #[display("acc + {0}")]
    Add(i64),
    #[display("{0} - acc")]
    Sub(i64),
}

impl Action {
    fn apply(&self, x: i64) -> i64 {
        match self {
            Action::Add(a) => x.saturating_add(*a),
            Action::Sub(s) => s.saturating_sub(x),
        }
    }
}

#[derive(Debug, Clone, Deref, DerefMut, PartialEq, Eq, Hash)]
struct Range(RangeInclusive<i64>);

impl Range {
    fn apply_action(&self, action: Action) -> Self {
        let (first, second) = (action.apply(*self.start()), action.apply(*self.end()));
        Self(if first < second { first..=second } else { second..=first })
    }

    fn overlap(&self, other: &Range) -> Option<Self> {
        (!(self.end() < other.start() || self.start() > other.end()))
            .then_some(Self(*self.start().max(other.start())..=*self.end().min(other.end())))
    }

    fn apply_condition(&self, condition: Option<Condition>) -> [Option<Self>; 2] {
        let cond_range = Range(match condition {
            Some(Condition::Lt(x)) => i64::MIN..=(x - 1),
            Some(Condition::Gt(x)) => x + 1..=i64::MAX,
            None => i64::MIN..=i64::MAX,
        });

        if let Some(overlap) = self.overlap(&cond_range) {
            let left_no_overlap = (self.start() < overlap.start())
                .then_some(Range(*self.start()..=overlap.start().saturating_sub(1)));

            let right_no_overlap = (self.end() > overlap.end())
                .then_some(Range(overlap.end().saturating_add(1)..=*self.end()));

            [Some(overlap), left_no_overlap.or(right_no_overlap)]
        } else {
            [None, Some(self.clone())]
        }
    }

    fn apply(&self, action: Action, condition: Option<Condition>) -> [Option<Self>; 2] {
        let [overlap, non_overlap] = self.apply_condition(condition);

        [overlap.map(|r| r.apply_action(action)), non_overlap]
    }
}

type Instruction = (Action, Option<Condition>);

fn part1(instructions: &[Instruction]) -> i64 {
    instructions.iter().fold(2026_i64, |acc, instr| match instr {
        (_, Some(Condition::Lt(x))) if acc >= *x => acc,
        (_, Some(Condition::Gt(x))) if acc <= *x => acc,
        (action, _) => action.apply(acc),
    })
}

fn part2(instructions: &[Instruction]) -> usize {
    instructions
        .iter()
        .copied()
        .fold(HashMap::from([(Range(i64::MIN..=i64::MAX), 1)]), |ranges, (action, condition)| {
            ranges
                .into_iter()
                .flat_map(|(r, count)| {
                    r.apply(action, condition).into_iter().flatten().map(move |r| (r, count))
                })
                .fold(HashMap::new(), |mut acc, (r, count)| {
                    *acc.entry(r).or_default() += count;
                    acc
                })
        })
        .into_iter()
        .filter_map(|(r, count)| r.contains(&2026).then_some(count))
        .sum()
}

#[aoc_main]
fn solve(input: Input) -> impl Into<Solution> {
    let instructions: Vec<Instruction> = input
        .lines()
        .map(|line| {
            let parts = line.split(" if ").collect_vec();
            (parts[0][6..].parse().unwrap(), parts.get(1).map(|p| p.parse().unwrap()))
        })
        .collect_vec();

    (part1(&instructions), part2(&instructions))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_apply_condition() {
        assert_eq!(
            Range(1..=5).apply_condition(Some(Condition::Lt(1))),
            [None, Some(Range(1..=5))]
        );
        assert_eq!(
            Range(1..=5).apply_condition(Some(Condition::Gt(5))),
            [None, Some(Range(1..=5))]
        );
        assert_eq!(Range(1..=5).apply_condition(None), [Some(Range(1..=5)), None]);
        assert_eq!(
            Range(1..=5).apply_condition(Some(Condition::Lt(3))),
            [Some(Range(1..=2)), Some(Range(3..=5))]
        );
        assert_eq!(
            Range(1..=5).apply_condition(Some(Condition::Gt(3))),
            [Some(Range(4..=5)), Some(Range(1..=3))]
        );

        assert_eq!(Range(1..=i64::MAX).apply_action(Action::Add(1)), Range(2..=i64::MAX));
        assert_eq!(Range(i64::MIN..=1).apply_action(Action::Add(-1)), Range(i64::MIN..=0));

        assert_eq!(Range(i64::MIN..=5).apply_action(Action::Sub(1)), Range(-4..=i64::MAX));
        assert_eq!(Range(5..=i64::MAX).apply_action(Action::Sub(-1)), Range(i64::MIN..=-6));
    }

    #[test]
    fn test_examples() {
        use utils::assert_example;
        assert_example!(
            r#"
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359
                "#,
            3545,
            40
        );
    }
}
