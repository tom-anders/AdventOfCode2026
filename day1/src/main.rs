use aoc_derive::aoc_main;
use itertools::Itertools;
#[allow(unused_imports)]
use utils::ParseInput;
use utils::*;

#[aoc_main]
fn solve(input: Input) -> impl Into<Solution> {
    let sorted = usize::parse_lines(&input)
        .counts()
        .into_iter()
        .sorted_by_key(|(_, count)| *count)
        .map(|(id, _)| id);

    (sorted.clone().rev().take(3).product_usize(), sorted.clone().take(3).product_usize())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_examples() {
        use utils::assert_example;
        assert_example!(
            r#"57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76"#,
            186276,
            193050
        );
    }
}
