use std::{collections::{HashSet, VecDeque}, fmt};

use crate::ForestTile::{Ground, Tree};

advent_of_code::solution!(3);

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ForestTile {
    Ground,
    Tree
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
                    && (tree_coords.contains(&(i+diff, left))) 
                    && (tree_coords.contains(&(i+diff, *right)));
                if valid_square {
                    squares += 1;
                }
            }
        }
    }
    Some(squares)
}

pub fn part_two(input: &str) -> Option<u64> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(30));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
