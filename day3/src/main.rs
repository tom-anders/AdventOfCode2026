use aoc_derive::aoc_main;
use itertools::Itertools;
#[allow(unused_imports)]
use lazy_regex::regex;
#[allow(unused_imports)]
use utils::ParseInput;
use utils::{grid::Grid, math::Vec2D, *};

fn check_square(grid: &Grid<char>, pos: Vec2D, size: i64, offset: i64) -> bool {
    let top_right = pos + Vec2D::new(size - offset, offset);
    let bottom_right = top_right + Vec2D::new(-offset, size - offset);
    let bottom_left = bottom_right + Vec2D::new(-(size - offset), -offset);
    [top_right, bottom_right, bottom_left].into_iter().all(|pos| grid.get(pos) == Some(&'#'))
}

#[aoc_main]
fn solve(input: Input) -> impl Into<Solution> {
    let grid = input.char_grid();
    let max_size = grid.num_rows().min(grid.num_cols()) as i64;

    let trees = grid.iter().filter_map(|(pos, c)| (*c == '#').then_some(pos)).collect_vec();

    let part1 = trees
        .iter()
        .map_sum(|pos| (1..max_size).filter_count(|size| check_square(&grid, *pos, *size, 0)));

    let part2 = trees.iter().map_sum(|&pos| {
        (1..max_size).map_sum(|size| {
            (0_i64..size).filter_count(|&offset| check_square(&grid, pos, size, offset))
        })
    });

    (part1, part2)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_examples() {
        use utils::assert_example;
        assert_part2!(
            "
.#...
....#
.....
#....
...#.
",
            1
        );

        assert_example!(
            r#"
#.#.#
.....
#.#.#
.....
#.#.#
"#,
            5
        );
        assert_part2!(
            "
#...#
.....
.....
.....
#...#
",
            1
        );
    }
}
