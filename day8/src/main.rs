use std::os::unix::raw::blksize_t;

use aoc_derive::aoc_main;
use itertools::{
    FoldWhile::{Continue, Done},
    Itertools,
};
#[allow(unused_imports)]
use lazy_regex::regex;
#[allow(unused_imports)]
use utils::ParseInput;
use utils::*;

//                a    b    c    d    e    |    a    |    c    b    |    e    d    c    |    c    a    e    d | ...
//  global index  1    2    3    4    5         6         7    8         9    10   11        12   13   14   15
//        block:  0    0    0    0    0         1         2    2         3    3    3         4    4    4    4
//   prev index:                                1         3    2         5    4    3         7    6    5    4

fn find_block(seed: &str, x: usize) -> usize {
    assert!(x > seed.len());

    // Find next integer n that solves (n*(n+1))/2 = x
    (-0.5 + (0.25 + 2.0 * (x - seed.len()) as f64).sqrt()).ceil() as usize
}

fn find_prev_index(seed: &str, x: usize) -> usize {
    let block = find_block(seed, x);

    let last_index_in_block = seed.len() + (block * (block + 1)) / 2;

    last_index_in_block - x + block
}

fn resolve(seed: &str, x: usize) -> char {
    if x <= seed.len() {
        seed.chars().nth(x - 1).unwrap()
    } else {
        resolve(seed, find_prev_index(seed, x))
    }
}

fn find_password(seed: &str, start: usize, len: usize) -> String {
    (start..start + len).map(|x| resolve(seed, x)).collect()
}

#[aoc_main]
fn solve(input: Input) -> impl Into<Solution> {
    let (seed, start, len) = input.lines().collect_tuple().unwrap();
    let seed = seed.split_whitespace().last().unwrap().to_string();
    let start = start.split_whitespace().last().unwrap().parse().unwrap();
    let len = len.split_whitespace().last().unwrap().parse().unwrap();

    (find_password(&seed, start, len), find_password(&seed, 100000000000000 + start, len))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_examples() {
        use utils::assert_example;
        assert_example!(
            r#"
Seed: abcde
Password start: 60
Password length: 8
                "#,
            "dceacbed",
            "edebcaac"
        );
    }
}
