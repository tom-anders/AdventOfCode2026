use aoc_derive::aoc_main;
use itertools::Itertools;
#[allow(unused_imports)]
use lazy_regex::regex;
#[allow(unused_imports)]
use utils::ParseInput;
use utils::*;

#[derive(Debug, Clone, Copy, Hash, Eq, PartialEq)]
struct Waypoint(char);

impl Waypoint {
    fn pos(&self) -> usize {
        match self.0 {
            'r' => 0,
            'o' => 1,
            'y' => 2,
            'g' => 3,
            'b' => 4,
            'v' => 5,
            _ => unreachable!(),
        }
    }

    fn distance(&self, other: &Waypoint) -> usize {
        let num_points = 6;

        if self.0 == other.0 {
            num_points
        } else if self.pos() <= other.pos() {
            other.pos() - self.pos()
        } else {
            num_points - (self.pos() - other.pos())
        }
    }
}

#[aoc_main]
fn solve(input: Input) -> impl Into<Solution> {
    let points = input.as_str().trim().chars().map(Waypoint).collect_vec();

    let part1 = points
        .iter()
        .copied()
        .fold((Waypoint('r'), 0), |(pos, dist), p| (p, dist + pos.distance(&p)))
        .1;

    let part2 = {
        let mut dist = 0;
        let mut pos = Waypoint('r');
        let mut points = points.into_iter().counts();

        while points.values().any(|&c| c != 0) {
            let (best_next, count) = points
                .iter_mut()
                .filter(|(_, c)| **c != 0)
                .max_by_key(|(p, _)| pos.distance(p))
                .unwrap();
            *count -= 1;

            dist += pos.distance(best_next);
            pos = *best_next;
        }
        dist
    };

    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_examples() {
        use utils::assert_example;
        assert_example!(r#"obbvb"#, 16);

        assert_part2!("rybryb", 32);
    }
}
