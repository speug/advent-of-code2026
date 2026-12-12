use std::{
    collections::{HashSet, VecDeque},
    fmt,
};

use advent_of_code::Vec2;

use crate::ForestTile::{Ground, Tree};

advent_of_code::solution!(3);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ForestTile {
    Ground,
    Tree,
}

#[derive(Debug)]
pub enum ForestTileError {
    InvalidChar(char),
}

impl fmt::Display for ForestTileError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ForestTileError::InvalidChar(c) => {
                write!(
                    f,
                    "char {c} does not correspond to a forest tile: must be either '.' or '#'"
                )
            }
        }
    }
}

impl std::error::Error for ForestTileError {}

impl TryFrom<char> for ForestTile {
    type Error = ForestTileError;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            '.' => Ok(Ground),
            '#' => Ok(Tree),
            other => Err(ForestTileError::InvalidChar(other)),
        }
    }
}

pub fn part_one(input: &str) -> Option<u64> {
    let mut tree_rows: Vec<VecDeque<usize>> = Vec::new();
    let mut tree_coords = HashSet::new();
    for (i, line) in input.lines().enumerate() {
        let mut row = VecDeque::new();
        for (j, char) in line.chars().enumerate() {
            let tile = ForestTile::try_from(char).ok()?;
            if tile == Tree {
                row.push_back(j);
                tree_coords.insert((i, j));
            }
        }
        tree_rows.push(row);
    }
    let h = tree_rows.len();
    let mut squares = 0;
    for (i, row) in tree_rows.iter_mut().enumerate() {
        while let Some(left) = row.pop_front() {
            for right in row.iter() {
                let diff = right - left; // width of one size
                let valid_square = (i + diff < h)
                    && (tree_coords.contains(&(i + diff, left)))
                    && (tree_coords.contains(&(i + diff, *right)));
                if valid_square {
                    squares += 1;
                }
            }
        }
    }
    Some(squares)
}

fn tile_at(grid: &[Vec<ForestTile>], p: Vec2<isize>) -> Option<ForestTile> {
    let r = usize::try_from(p.x).ok()?;
    let c = usize::try_from(p.y).ok()?;
    grid.get(r)?.get(c).copied()
}

fn count_squares(grid: &[Vec<ForestTile>], i: usize, j: usize, w: usize, h: usize) -> u64 {
    //  bottom row cannot form squares
    if i == h - 1 {
        return 0;
    }
    // rightmost column cannot form squares
    if j == w - 1 {
        return 0;
    }
    let mut squares = 0;
    // check current row + below
    for ii in i..h {
        // check columns to the right (i, j is top-left corner)
        for jj in j + 1..w {
            if grid[ii][jj] == ForestTile::Tree {
                let a = Vec2::new(i as isize, j as isize);
                let b = Vec2::new(ii as isize, jj as isize);
                let side = (b - a).rotate_cw();
                let (c, d) = (a + side, b + side);
                if tile_at(grid, c) == Some(Tree) && tile_at(grid, d) == Some(Tree) {
                    squares += 1;
                }
            }
        }
    }
    squares
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut grid: Vec<Vec<ForestTile>> = Vec::new();
    for line in input.lines() {
        let mut row = Vec::new();
        for c in line.chars() {
            let tile = ForestTile::try_from(c).ok()?;
            row.push(tile);
        }
        grid.push(row);
    }
    let h = grid.len();
    let w = grid[0].len();
    let mut squares = 0;
    for (i, row) in grid.iter().enumerate() {
        for (j, tile) in row.iter().enumerate() {
            if *tile == ForestTile::Tree {
                squares += count_squares(&grid, i, j, w, h);
            }
        }
    }
    Some(squares)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(30));
    }

    /// All example maps from the part one puzzle text, with their expected square counts.
    const PART_ONE_EXAMPLES: &[(&[&str], u64)] = &[
        // one square each
        (&["#...#", ".....", ".....", ".....", "#...#"], 1),
        (&[".#..#", ".....", ".....", ".#..#", "....."], 1),
        (&[".....", ".....", ".##..", ".##..", "....."], 1),
        (&["#.###", ".##.#", "##.##", ".#.#.", ".##.#"], 1),
        // two squares each
        (&["#..#", ".##.", ".##.", "#..#"], 2),
        (&["#...#", ".....", "..#.#", ".....", "#.#.#"], 2),
        (
            &[
                "#...#..", ".......", "..#...#", ".......", "#...#..", ".......", "..#...#",
            ],
            2,
        ),
        (&[".##..", ".##.#", ".....", "#.##.", "..##."], 2),
        // four small and one large
        (&["#.#.#", ".....", "#.#.#", ".....", "#.#.#"], 5),
        // fully filled
        (&["#####", "#####", "#####", "#####", "#####"], 30),
    ];

    #[test]
    fn test_part_one_all_examples() {
        for (rows, expected) in PART_ONE_EXAMPLES {
            let map = rows.join("\n");
            assert_eq!(part_one(&map), Some(*expected), "map:\n{map}");
        }
    }

    /// All example maps from the part two puzzle text, with their expected square counts.
    const PART_TWO_EXAMPLES: &[(&[&str], u64)] = &[
        // one square each
        (&["#...#", ".....", ".....", ".....", "#...#"], 1),
        (&[".#...", "....#", ".....", "#....", "...#."], 1),
        (&["..#..", ".....", "#...#", ".....", "..#.."], 1),
        (
            &[
                "....#..", ".......", "#......", ".......", "......#", ".......", "..#....",
            ],
            1,
        ),
        // six squares each: four small, one medium, one large
        (
            &[
                "#..#..#", ".......", ".......", "#..#..#", ".......", ".......", "#..#..#",
            ],
            6,
        ),
        (
            &[
                "..#....", "....#..", ".#....#", "...#...", "#....#.", "..#....", "....#..",
            ],
            6,
        ),
        // five squares
        (&["#.###", ".##.#", "##.##", ".#.#.", ".##.#"], 5),
        // fully filled
        (
            &[
                "#######", "#######", "#######", "#######", "#######", "#######", "#######",
            ],
            196,
        ),
    ];

    #[test]
    fn test_part_two_all_examples() {
        for (rows, expected) in PART_TWO_EXAMPLES {
            let map = rows.join("\n");
            assert_eq!(part_two(&map), Some(*expected), "map:\n{map}");
        }
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(50));
    }
}
