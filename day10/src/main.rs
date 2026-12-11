use std::{
    collections::{
        hash_map::Entry::{Occupied, Vacant},
        HashMap,
    },
    iter::zip,
    time::Instant,
};

use aoc_derive::aoc_main;
use derive_more::{Deref, DerefMut};
use itertools::Itertools;
#[allow(unused_imports)]
use lazy_regex::regex;
use parse_display::{Display, FromStr};
#[allow(unused_imports)]
use utils::ParseInput;
use utils::{graphs::bfs_predicate, grid::Grid, math::Vec2D, *};

use crate::Tile::{Crystal, Robot, Shelter};

#[derive(Debug, Clone, Copy, PartialEq, Hash, Display, FromStr)]
enum Tile {
    #[display("@")]
    Robot,
    #[display(".")]
    Path,
    #[display("#")]
    Crystal,
    #[display("S")]
    Shelter,
}

#[derive(Debug, Deref, DerefMut, Clone)]
struct Map(Grid<Tile>);

impl graphs::UnweightedGraph for Map {
    type Node = Vec2D;

    fn neighbors<'a, 'b: 'a>(
        &'a self,
        pos: &'b Self::Node,
    ) -> impl Iterator<Item = Self::Node> + 'a {
        pos.orthogonal_neighbors().filter(|n| self.get(n).unwrap() != &Crystal)
    }
}

impl Map {
    fn new(s: &str) -> Self {
        Self(s.trim().lines().map(|s| s.chars().map(|c| c.to_string().parse().unwrap())).collect())
    }

    fn solve_part1(&self) -> usize {
        self.iter()
            .filter_map(|(pos, tile)| (*tile == Robot).then_some(pos))
            .map(|robot| {
                bfs_predicate(self, robot, |pos| self.get(pos) == Some(&Shelter)).distance.unwrap()
            })
            .sum()
    }

    fn swap(&mut self, old: &[Vec2D], new: &[Vec2D]) {
        for (old, new) in zip(old, new) {
            self.0.swap(*old, *new);
        }
    }

    fn solve_part2_impl(
        &mut self,
        robots: &[Vec2D],
        shelters: &[Vec2D],
        shelter_distance: &HashMap<Vec2D, usize>,
        steps: usize,
        curr_best: &mut usize,
        visited: &mut HashMap<Vec<Vec2D>, usize>,
    ) {
        if robots == shelters {
            *curr_best = steps.min(*curr_best);
            return;
        }

        match visited.entry(robots.to_vec()) {
            Occupied(mut entry) => {
                if *entry.get() <= steps {
                    return;
                } else {
                    entry.insert(steps);
                };
            }
            Vacant(e) => {
                e.insert(steps);
            }
        }

        let max_distance = robots.iter().map(|r| shelter_distance.get(r).unwrap()).max().unwrap();

        if steps + max_distance > *curr_best {
            return;
        }

        for next_robots in [(1, 0), (-1, 0), (0, 1), (0, -1)]
            .map(Vec2D::from)
            .into_iter()
            .filter_map(|offset| {
                let new_robots = robots
                    .iter()
                    .map(
                        |&r| if self.get(r + offset).unwrap() == &Crystal { r } else { r + offset },
                    )
                    .collect_vec();
                (new_robots != *robots).then_some(new_robots)
            })
            .sorted_unstable_by_key(|new_robots| {
                new_robots.iter().map(|r| *shelter_distance.get(r).unwrap()).sorted().collect_vec()
            })
            .collect_vec()
        {
            self.swap(robots, &next_robots);
            self.solve_part2_impl(
                &next_robots,
                shelters,
                shelter_distance,
                steps + 1,
                curr_best,
                visited,
            );
            self.swap(robots, &next_robots);
        }
    }

    fn solve_part2(&self) -> usize {
        let mut best = usize::MAX;

        let shelter_distances = self
            .iter()
            .filter(|&(_, t)| *t != Crystal)
            .map(|(pos, _)| {
                (
                    pos,
                    bfs_predicate(self, pos, |pos| self.get(pos) == Some(&Shelter))
                        .distance
                        .unwrap(),
                )
            })
            .collect();

        let start = Instant::now();
        self.clone().solve_part2_impl(
            &self.iter().filter_map(|(pos, r)| (*r == Robot).then_some(pos)).collect_vec(),
            &self.iter().filter_map(|(pos, s)| (*s == Shelter).then_some(pos)).collect_vec(),
            &shelter_distances,
            0,
            &mut best,
            &mut HashMap::new(),
        );
        println!("Took {:?}", Instant::now() - start);
        best
    }
}

#[aoc_main]
fn solve(input: Input) -> impl Into<Solution> {
    let maps = input.blocks().map(Map::new).collect_vec();

    (
        maps.iter().map(|m| m.solve_part1()).product_usize(),
        maps.iter().map(|m| m.solve_part2()).product_usize(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_examples() {
        use utils::assert_example;
        assert_example!(
            r#"
###################
#@#...#@....#@....#
#.#.#.#.###.#.#####
#...#.#.#.#.#.#...#
#.#####.#.#.#.#.#.#
#....S#...#S#...#S#
###################

#########################
#@..#.#@....#@..#.#@....#
#.###.#.#####.#.#.#####.#
#.....#.#...#.#.#.#.#...#
#####.#.#.###.###.#.#.###
#....S#....S#....S#....S#
#########################

#########################
#@..#...#@....#.#@......#
#.#.#.#.#.#####.#.#.#####
#.#...#.#.#.....#.#.....#
#.#######.#.###.#.#####.#
#...#...#.#...#.#.#...#.#
#.#.#.###.###.#.#.###.#.#
#.#....S#.....#S#...#..S#
#########################
                "#,
            48384,
            21 * 16 * 34
        );
    }
}
