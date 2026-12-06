use std::{
    collections::{BTreeSet, HashMap, HashSet},
    str::FromStr,
};

use aoc_derive::aoc_main;
use derive_more::{Deref, DerefMut, From};
use itertools::Itertools;
#[allow(unused_imports)]
use lazy_regex::regex;
use num::Integer;
#[allow(unused_imports)]
use utils::ParseInput;
use utils::{
    graphs::{UnweightedGraph, bfs},
    grid::Grid,
    math::Vec2D,
    *,
};

#[derive(Debug)]
struct Connection {
    from: Id,
    to: Vec<Id>,
}

impl FromStr for Connection {
    type Err = !;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let (from, to) = s.split_once('-').unwrap();
        Ok(Connection {
            from: from.parse().unwrap(),
            to: to.split(',').map(|n| n.parse().unwrap()).collect(),
        })
    }
}

type Id = i64;

#[derive(Debug, Default, Clone, PartialEq, Eq, Hash)]
struct Node {
    neighbors: BTreeSet<Id>,
    coordinates: Option<Vec2D>,
}

#[derive(Debug, Clone, Deref, DerefMut, From, Default)]
struct LightGrid(HashMap<Id, Node>);

impl From<&Input> for LightGrid {
    fn from(input: &Input) -> Self {
        let connections = Connection::parse_lines(input).collect_vec();

        connections.iter().fold(LightGrid::default(), |mut grid, connection| {
            grid.entry(connection.from)
                .or_default()
                .neighbors
                .extend(connection.to.iter().copied());

            for &to in &connection.to {
                grid.entry(to).or_default().neighbors.insert(connection.from);
            }

            grid
        })
    }
}

impl LightGrid {
    fn corners(&self) -> Vec<Id> {
        self.iter()
            .filter_map(|(id, node)| (node.neighbors.len() == 2).then_some(*id))
            .collect_vec()
    }

    fn shortest_path(&self, n1: Id, n2: Id) -> Vec<Id> {
        bfs(self, n1, n2).path.unwrap()
    }
}

impl UnweightedGraph for LightGrid {
    type Node = Id;

    fn neighbors<'a, 'b: 'a>(
        &'a self,
        node: &'b Self::Node,
    ) -> impl Iterator<Item = Self::Node> + 'a {
        self[node].neighbors.iter().copied()
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Hash)]
struct KnownNode {
    id: Id,
    coordinates: Vec2D,
}

fn find_diagonal(grid: &LightGrid) -> Vec<Id> {
    let mut visited = HashSet::<Id>::new();

    let mut diagonal = vec![*grid.corners().first().unwrap()];

    loop {
        let curr = diagonal.last().unwrap();

        let next_neighbors = grid
            .get(curr)
            .unwrap()
            .neighbors
            .iter()
            .filter(|id| !visited.contains(id))
            .collect_vec();
        if next_neighbors.is_empty() {
            return diagonal;
        }

        visited.extend(next_neighbors.iter().copied());

        let (n1, n2) = next_neighbors.iter().collect_tuple().unwrap();

        let next_node = grid
            .get(n1)
            .unwrap()
            .neighbors
            .intersection(&grid.get(n2).unwrap().neighbors)
            .filter(|n| *n != curr)
            .copied()
            .collect_vec();

        assert_eq!(next_node.len(), 1);

        diagonal.push(next_node[0]);
    }
}

fn solve_part1(grid: &LightGrid) -> Id {
    let diagonal = find_diagonal(grid);

    assert!(diagonal.len().is_odd());

    diagonal[diagonal.len() / 2]
}

fn solve_part2(grid: &LightGrid, target_id: Id, known: &[KnownNode]) -> String {
    let corners = grid.corners();

    corners
        .iter()
        .copied()
        .permutations(corners.len())
        .find_map(|corners| {
            let (top_left, top_right, _bottom_left, bottom_right) =
                corners.iter().copied().collect_tuple().unwrap();

            let top_row_nodes = grid.shortest_path(top_left, top_right);
            let num_diagonal_nodes = grid.shortest_path(top_left, bottom_right).len();

            if top_row_nodes.len() > num_diagonal_nodes {
                return None;
            }

            let mut unfolded_grid = vec![top_row_nodes];

            let mut prev_top_left = top_left;
            let mut prev_top_right = top_right;

            while let Some(next_top_left) = grid[&prev_top_left]
                .neighbors
                .iter()
                .find(|neigh| unfolded_grid.iter().all(|row| row.iter().all(|node| node != *neigh)))
            {
                let next_top_right = grid[&prev_top_right]
                    .neighbors
                    .iter()
                    .find(|neigh| {
                        unfolded_grid.iter().all(|row| row.iter().all(|node| node != *neigh))
                    })
                    .unwrap();

                unfolded_grid.push(grid.shortest_path(*next_top_left, *next_top_right));
                (prev_top_left, prev_top_right) = (*next_top_left, *next_top_right);
            }

            let unfolded_grid: Grid<Id> = unfolded_grid.into_iter().collect();

            let pos0 = unfolded_grid.find_position(&known[0].id).unwrap();
            let transform = |p| p + known[0].coordinates - pos0;

            known[1..]
                .iter()
                .all(|k| transform(unfolded_grid.find_position(&k.id).unwrap()) == k.coordinates)
                .then_some(transform(unfolded_grid.find_position(&target_id).unwrap()))
                .map(|res| format!("{},{}", res.x, res.y))
        })
        .unwrap()
}

#[aoc_main]
fn solve(input: Input) -> impl Into<Solution> {
    let mut grid = LightGrid::from(&input);

    let part1 = solve_part1(&grid);

    grid.get_mut(&1).unwrap().coordinates = Some(Vec2D::new(47, 30));
    (
        part1,
        solve_part2(
            &grid,
            2026,
            &[
                KnownNode { id: 1, coordinates: (47, 30).into() },
                KnownNode { id: 2, coordinates: (29, 59).into() },
                KnownNode { id: 3, coordinates: (56, 35).into() },
            ],
        ),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_examples() {
        let grid = LightGrid::from(&Input::from(
            r#"
7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
"#,
        ));

        assert_eq!(solve_part1(&grid), 6);

        assert_eq!(
            solve_part2(
                &grid,
                7,
                &[
                    KnownNode { id: 1, coordinates: (11, 20).into() },
                    KnownNode { id: 2, coordinates: (10, 22).into() },
                    KnownNode { id: 3, coordinates: (12, 20).into() },
                ],
            ),
            "12,22",
        );
    }
}
