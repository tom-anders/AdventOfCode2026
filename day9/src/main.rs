#![feature(hash_set_entry)]
use std::{
    collections::{
        HashSet,
        hash_set::Entry::{Occupied, Vacant},
    },
    hash::Hash,
};

use aoc_derive::aoc_main;
use derive_more::{Deref, DerefMut, Display, From, Unwrap};
use itertools::Itertools;
#[allow(unused_imports)]
use lazy_regex::regex;
use strum::IntoEnumIterator;
#[allow(unused_imports)]
use utils::ParseInput;
use utils::{grid::Grid, math::Vec2D, *};

#[derive(Debug, PartialEq, Clone, Copy, Display, Eq, Hash, strum::EnumIter)]
enum Trace {
    #[display("│")]
    Ver,
    #[display("─")]
    Hor,
    #[display("└")]
    UpRight,
    #[display("┌")]
    RightDown,
    #[display("┐")]
    DownLeft,
    #[display("┘")]
    LeftUp,
}

#[derive(Debug, PartialEq, Clone, Copy, From, Display, Unwrap, Eq, Hash)]
enum Tile {
    #[display("#")]
    Blocked,
    #[display(".")]
    Open,
    #[display("{_0}")]
    Trace(Trace),
}

impl Trace {
    fn new(c: char) -> Self {
        use Trace::*;
        match c {
            '|' => Ver,
            '-' => Hor,
            'L' => UpRight,
            'J' => LeftUp,
            'F' => RightDown,
            '7' => DownLeft,
            _ => panic!("unexpected trace `{c}`"),
        }
    }

    fn fits_tile(&self, tile: Tile, dir: Dir) -> bool {
        use Dir::*;
        use Trace::*;
        match tile {
            Tile::Blocked => !matches!(
                (self, dir),
                (Hor | RightDown | UpRight, Right)
                    | (Hor | LeftUp | DownLeft, Left)
                    | (Ver | LeftUp | UpRight, Up)
                    | (Ver | DownLeft | RightDown, Down)
            ),
            Tile::Open => true,
            Tile::Trace(trace) => self.fits_trace(trace, dir),
        }
    }

    fn fits_trace(&self, other: Trace, dir: Dir) -> bool {
        use Dir::*;
        use Trace::*;
        match (self, dir, other) {
            (Ver | UpRight | LeftUp, Up, Ver | DownLeft | RightDown) => true,
            (Hor | RightDown | UpRight, Right, Hor | LeftUp | DownLeft) => true,

            (Hor | RightDown | DownLeft, Up, Hor | LeftUp | UpRight) => true,
            (Ver | DownLeft | LeftUp, Right, Ver | UpRight | RightDown) => true,

            (_, Down, _) => other.fits_trace(*self, dir.opposite()),
            (_, Left, _) => other.fits_trace(*self, dir.opposite()),

            _ => false,
        }
    }

    fn cost(&self) -> i64 {
        use Trace::*;
        match self {
            Ver => 2,
            Hor => 3,
            RightDown => 5,
            DownLeft => 7,
            UpRight => 11,
            LeftUp => 13,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, strum::EnumIter)]
enum Dir {
    Up,
    Right,
    Down,
    Left,
}

impl Dir {
    fn opposite(&self) -> Self {
        use Dir::*;
        match self {
            Up => Down,
            Right => Left,
            Down => Up,
            Left => Right,
        }
    }

    fn offset(&self) -> Vec2D {
        use Dir::*;
        match self {
            Up => Vec2D::new(0, -1),
            Right => Vec2D::new(1, 0),
            Down => Vec2D::new(0, 1),
            Left => Vec2D::new(-1, 0),
        }
    }
}

impl Tile {
    fn new(c: char) -> Self {
        match c {
            '#' => Tile::Blocked,
            '.' => Tile::Open,
            c => Tile::Trace(Trace::new(c)),
        }
    }

    fn cost(&self) -> i64 {
        match self {
            Tile::Trace(trace) => trace.cost(),
            _ => 0,
        }
    }
}

#[derive(Debug, Deref, DerefMut, Clone, Display, PartialEq, Eq, Hash)]
struct Board(Grid<Tile>);

impl Board {
    fn new(input: &str) -> Self {
        Self(input.trim().lines().map(|s| s.chars().map(Tile::new)).collect::<Grid<Tile>>())
    }

    fn set(&mut self, tiles: impl IntoIterator<Item = (Vec2D, impl Into<Tile>)>) {
        for (pos, tile) in tiles.into_iter() {
            self.set_one(pos, tile.into());
        }
    }

    fn set_one(&mut self, pos: Vec2D, tile: impl Into<Tile>) {
        *self.get_mut(pos).unwrap() = tile.into();
    }

    fn clear(&mut self, positions: impl Iterator<Item = Vec2D>) {
        for pos in positions {
            *self.get_mut(pos).unwrap() = Tile::Open;
        }
    }

    fn is_open(&self, pos: Vec2D) -> bool {
        matches!(self.get(pos), Some(Tile::Open))
    }

    fn neighbor(&self, pos: Vec2D, dir: Dir) -> Option<&Tile> {
        self.get(pos + dir.offset())
    }

    fn fits(&self, pos: impl Into<Vec2D>, trace: Trace) -> bool {
        let pos = pos.into();
        Dir::iter()
            .all(|dir| trace.fits_tile(*self.neighbor(pos, dir).unwrap_or(&Tile::Blocked), dir))
    }

    fn fitting_tiles(&self, pos: Vec2D) -> Vec<Trace> {
        if self.is_open(pos) {
            Trace::iter().filter(move |&trace| self.fits(pos, trace)).collect_vec()
        } else {
            vec![]
        }
    }

    fn find_exact_fit(&self, pos: Vec2D) -> Option<Trace> {
        match self.get(pos) {
            Some(Tile::Open) => {
                let mut fit = None;
                for t in Trace::iter() {
                    if self.fits(pos, t) {
                        if fit.is_some() {
                            return None;
                        }
                        fit = Some(t);
                    }
                }
                fit
            }
            _ => None,
        }
    }

    // fn illegal_position(&self, pos: Vec2D) -> bool {
    //     self.orthogonal_neighbors(&pos).any(|pos| {
    //         matches!(self.get(pos), Some(Tile::Open)) && self.fitting_tiles(pos).is_empty()
    //     })
    // }

    fn empty_regions(&self) -> Vec<Vec<Vec2D>> {
        let mut visited = HashSet::new();
        let mut regions = Vec::new();

        let empty_coords: HashSet<Vec2D> = self
            .iter()
            .filter_map(|(pos, tile)| matches!(tile, Tile::Open).then_some(pos))
            .collect();

        for pos in &empty_coords {
            match visited.entry(*pos) {
                Vacant(e) => e.insert(),
                Occupied(_) => continue,
            };

            let mut region = Vec::new();
            region.push(*pos);

            let mut curr = vec![*pos];

            loop {
                let next = curr
                    .iter()
                    .flat_map(|c| self.orthogonal_neighbors(c))
                    .filter(|n| !region.contains(n) && empty_coords.contains(n))
                    .unique()
                    .collect_vec();
                if next.is_empty() {
                    break;
                }
                region.extend(next.iter());
                visited.extend(next.iter());
                curr = next;
            }

            regions.push(region);
        }

        regions
    }

    fn fill_exact_matches(&mut self) {
        let coords = self.coordinates_row_major().collect_vec();

        loop {
            let modified = coords.iter().any(|&pos| {
                if let Some(fit) = self.find_exact_fit(pos) {
                    self.set_one(pos, fit);
                    true
                } else {
                    false
                }
            });

            if !modified {
                return;
            }
        }
    }

    fn cost(&self) -> i64 {
        self.iter().map(|(pos, tile)| tile.cost() * (1 + 1000 * pos.x + pos.y)).sum()
    }

    fn total_slots(&self) -> i64 {
        self.iter().filter(|(_, tile)| !matches!(tile, Tile::Blocked)).count() as i64
    }

    fn find_loop(&self, pos: Vec2D) -> (bool, Vec<Vec2D>) {
        let mut prev_dir: Option<Dir> = None;

        let mut curr = pos;
        let mut visited = vec![curr];
        loop {
            let Tile::Trace(trace) = self.get(curr).unwrap() else {
                return (false, visited);
            };

            use Dir::*;
            let next_dir = match prev_dir {
                None => match trace {
                    Trace::Ver => Up,
                    Trace::Hor => Right,
                    Trace::UpRight => Right,
                    Trace::RightDown => Down,
                    Trace::DownLeft => Left,
                    Trace::LeftUp => Up,
                },
                Some(prev_dir) => match (trace, prev_dir) {
                    (Trace::Ver | Trace::Hor, dir) => dir,
                    (Trace::UpRight, Down) => Right,
                    (Trace::UpRight, Left) => Up,
                    (Trace::DownLeft, Up) => Left,
                    (Trace::DownLeft, Right) => Down,
                    (Trace::RightDown, Left) => Down,
                    (Trace::RightDown, Up) => Right,
                    (Trace::LeftUp, Right) => Up,
                    (Trace::LeftUp, Down) => Left,
                    _ => unreachable!("prev: {prev_dir:?}, trace: {trace:?}"),
                },
            };

            curr += next_dir.offset();
            visited.push(curr);
            prev_dir = Some(next_dir);

            match self.get(curr) {
                Some(Tile::Trace(_)) => {
                    if pos == curr {
                        // dirty fix for first tile added twice, can't be bothered to fix properly
                        // right now
                        visited.pop();
                        return (true, visited);
                    }
                }
                _ => return (false, visited),
            }
        }
    }
}

fn solve_region_impl(
    board: &mut Board,
    solutions: &mut Vec<Vec<(Vec2D, Trace)>>,
    path: &mut Vec<(Vec2D, Trace)>,
    remaining_region: &[Vec2D],
) {
    if remaining_region.is_empty() {
        if path.iter().any(|(pos, _)| board.find_loop(*pos).0) {
            // region contains a loop, reject
        } else {
            solutions.push(path.clone());
        }
        return;
    }

    let pos = remaining_region[0];
    let next_moves = board.fitting_tiles(pos);
    if next_moves.is_empty() {
        return;
    }

    for trace in next_moves {
        board.set_one(pos, trace);
        path.push((pos, trace));
        solve_region_impl(board, solutions, path, &remaining_region[1..]);
        board.set_one(pos, Tile::Open);
        path.pop();
    }
}

fn solve_region(board: &Board, region: &[Vec2D]) -> Vec<Vec<(Vec2D, Trace)>> {
    let mut solutions = vec![];
    solve_region_impl(&mut board.clone(), &mut solutions, &mut vec![], region);
    solutions
}

fn fill_board(board: &mut Board, solutions: &[Vec<Vec<(Vec2D, Trace)>>]) -> bool {
    if solutions.is_empty() {
        let (is_loop, traces) = board.find_loop((0, 0).into());
        return is_loop && traces.len() as i64 == board.total_slots();
    };

    for cand in &solutions[0] {
        board.set(cand.iter().copied());

        let rest = &solutions[1..];
        let early_loop = !rest.is_empty() && cand.iter().any(|(p, _)| board.find_loop(*p).0);

        if !early_loop && fill_board(board, rest) {
            return true;
        }
        board.clear(cand.iter().map(|(p, _)| *p));
    }
    false
}

fn part2(mut board: Board) -> Option<i64> {
    board.fill_exact_matches();

    let regions = board.empty_regions().into_iter().collect_vec();

    let (exact_solutions, other_solutions): (Vec<_>, Vec<_>) =
        regions.iter().map(|r| solve_region(&board, r.as_slice())).partition(|s| s.len() == 1);

    for s in exact_solutions {
        assert_eq!(s.len(), 1);
        board.set(s.first().unwrap().iter().copied());
    }

    fill_board(&mut board, &other_solutions).then(|| board.cost())
}

fn part1(mut board: Board) -> i64 {
    board.fill_exact_matches();
    board.cost()
}

#[aoc_main]
fn solve(input: Input) -> impl Into<Solution> {
    let board = Board::new(input.as_str());

    (part1(board.clone()), part2(board.clone()))
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;

    #[test]
    fn test_examples() {
        use utils::assert_example;

        let start = Instant::now();

        assert_example!(
            r#"
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........
                "#,
            1853455,
            2663193
        );

        println!("\n\nran tests in {:?}\n\n", Instant::now() - start);
    }
}
