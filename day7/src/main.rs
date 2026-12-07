use std::str::FromStr;

use aoc_derive::aoc_main;
use derive_more::{Deref, DerefMut, From};
use itertools::Itertools;
#[allow(unused_imports)]
use lazy_regex::regex;
#[allow(unused_imports)]
use utils::ParseInput;
use utils::{math::Vec2D, *};

use z3::{Solver, ast::Int};

#[derive(Debug, Clone)]
enum Location {
    At(Vec2D),
    Between(String, String),
    From(Vec2D, String),
}

impl FromStr for LocationMap {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(s.trim()
            .lines()
            .map(|line| {
                let words = line.split_whitespace().collect_vec();
                (
                    words[0].to_string(),
                    // Some midpoints are non-integer (if both x or both y coordinates are odd),
                    // so fix this by doubling everything to only have even x and y coordinates
                    // and thus integer endpoints everywhere.
                    // Ater solving, divide everything by 2 again to get the final solution
                    match words[2] {
                        "at" => Location::At(2 * extract_two_numbers(line)),
                        "between" => Location::Between(words[3].to_string(), words[5].to_string()),
                        _ => Location::From(
                            2 * extract_two_numbers(line),
                            words.last().unwrap().to_string(),
                        ),
                    },
                )
            })
            .collect_vec()
            .into())
    }
}

#[derive(Debug, Clone, Deref, DerefMut, From)]
struct LocationMap(Vec<(String, Location)>);

impl LocationMap {
    fn solve(&self, target: &str) -> Option<Vec2D> {
        let var_x = |name: &str| Int::new_const(format!("{name}.x"));
        let var_y = |name: &str| Int::new_const(format!("{name}.y"));

        let solver = Solver::new();

        for (name, loc) in self.iter() {
            match loc {
                Location::At(pos) => {
                    solver.assert(var_x(name).eq(pos.x));
                    solver.assert(var_y(name).eq(pos.y));
                }
                Location::Between(lhs, rhs) => {
                    solver.assert((var_x(lhs) + var_x(rhs)).eq(var_x(name) * 2));
                    solver.assert((var_y(lhs) + var_y(rhs)).eq(var_y(name) * 2));
                }
                Location::From(diff, from) => {
                    solver.assert(var_x(name).eq(var_x(from) + diff.x));
                    solver.assert(var_y(name).eq(var_y(from) + diff.y));
                }
            }
        }

        solver
            .solutions((var_x(target), var_y(target)), true)
            .next()
            .map(|(x, y)| Vec2D::new(x.as_i64().unwrap() / 2, y.as_i64().unwrap() / 2))
    }
}

fn format_loc(v: Vec2D) -> String {
    format!("{},{}", v.x, v.y)
}

#[aoc_main]
fn solve(input: Input) -> impl Into<Solution> {
    let map: LocationMap = input.as_str().parse().unwrap();

    (
        map.solve("SHOVEL").map(format_loc),
        map.solve("X").map(format_loc).unwrap_or("???".to_string()),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_examples() {
        assert_eq!(
            "
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
"
            .parse::<LocationMap>()
            .unwrap()
            .solve("SHOVEL"),
            Some(Vec2D::new(10185, 13797))
        );
    }
}
