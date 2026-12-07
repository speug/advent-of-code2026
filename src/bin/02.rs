use std::fmt;

use advent_of_code::count_occurrences;

use crate::Color::{Blue, Green, Orange, Red, Violet, Yellow};

const NUM_COLORS: u64 = 6;

advent_of_code::solution!(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
}

#[derive(Debug)]
pub enum ColorError {
    InvalidChar(char),
}

impl fmt::Display for ColorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ColorError::InvalidChar(c) => {
                write!(
                    f,
                    "color {c} is not a valid waypoint color: must be one of roygbv"
                )
            }
        }
    }
}

impl std::error::Error for ColorError {}

impl TryFrom<char> for Color {
    type Error = ColorError;
    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Red),
            'o' => Ok(Orange),
            'y' => Ok(Yellow),
            'g' => Ok(Green),
            'b' => Ok(Blue),
            'v' => Ok(Violet),
            other => Err(ColorError::InvalidChar(other)),
        }
    }
}

impl fmt::Display for Color {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Red => write!(f, "RED"),
            Orange => write!(f, "ORANGE"),
            Yellow => write!(f, "YELLOW"),
            Green => write!(f, "GREEN"),
            Blue => write!(f, "BLUE"),
            Violet => write!(f, "VIOLET"),
        }
    }
}

impl Color {
    pub fn distance_to(self, other: Color) -> u64 {
        ((other as i8 - self as i8 - 1).rem_euclid(NUM_COLORS as i8) + 1) as u64
    }
}

fn parse_input(input: &str) -> Vec<Color> {
    input
        .chars()
        .filter(|c| !c.is_whitespace())
        .filter_map(|c| Color::try_from(c).map_err(|e| eprint!("{e}")).ok())
        .collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    let program = parse_input(input);
    let mut current = Red;
    let mut out = 0;
    for col in program {
        let dist = current.distance_to(col);
        // println!("current color is {}, next {} (dist {})", current, col, dist);
        current = col;
        out += dist;
    }
    Some(out)
}

pub fn part_two(input: &str) -> Option<u64> {
    let program = parse_input(input);
    let prog_counts = count_occurrences(program);
    // look for the next color greedily
    let col_order = [Red, Violet, Blue, Green, Yellow, Orange];
    let mut reduced_counts = Vec::new();
    for col in col_order {
        if let Some(col_count) = prog_counts.get(&col) {
            reduced_counts.push((col, col_count));
        }
    }
    // println!("{:?}", reduced_counts);
    let mut current = Red;
    let mut out = 0;
    for (next_col, col_count) in reduced_counts {
        out += current.distance_to(next_col) + NUM_COLORS * (col_count - 1);
        current = next_col;
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(32));
    }
}
