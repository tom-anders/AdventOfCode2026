use std::str::FromStr;

use aoc_derive::aoc_main;
use derive_more::{Deref, DerefMut, From};
use itertools::Itertools;
use utils::*;

#[derive(Debug, Clone, PartialEq, From, Deref, DerefMut)]
struct Barcode(Vec<char>);

impl Barcode {
    fn solve(&self) -> Option<usize> {
        (1..self.len() + 1).find(|&num_instructions| {
            (0..num_instructions).all(|i| {
                let choices = (0..self.len() / num_instructions + 1)
                    .filter_map(|j| match self.get(j * num_instructions + i) {
                        None | Some('?') => None,
                        c => c.copied(),
                    })
                    .unique()
                    .collect_vec();

                choices.len() < 2
            })
        })
    }
}

impl FromStr for Barcode {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(Self(s.chars().collect()))
    }
}

#[aoc_main]
fn solve(input: Input) -> impl Into<Solution> {
    let codes = Barcode::parse_lines(&input).collect_vec();

    (
        codes.iter().map_sum(|target| {
            target.solve().unwrap_or_else(|| panic!("Failed to solve {target:?}"))
        }),
        Barcode(codes.iter().flat_map(|s| s.0.clone().into_iter()).collect_vec())
            .solve()
            .expect("Failed to solve code for part 2"),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_examples() {
        assert_part2!(
            r#"
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
                "#,
            16
        );

        assert_example!(
            r#"
rgbrgbrgbr
?rv
o??v???y
??bg?v??
??b?????
???
                "#,
            16
        );
    }
}
