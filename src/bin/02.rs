use std::fmt;

use crate::Color::{Blue, Green, Orange, Red, Violet, Yellow};

const NUM_COLORS: i8 = 6;

advent_of_code::solution!(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5
}

#[derive(Debug)]
pub enum ColorError {
    InvalidColor(char)
}

impl fmt::Display for ColorError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
           ColorError::InvalidColor(c) => {
            write!(f, "color {c} is not a valid waypoint color: must be one of roygbv")
           }
        }
    }
}

impl std::error::Error for ColorError {

}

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
            other => Err(ColorError::InvalidColor(other))
        }
    }
}

impl Color {
    pub fn distance_to(&self, other: Color) -> u64 {
        ((other as i8 - *self as i8 - 1).rem_euclid(NUM_COLORS) + 1) as u64
    }
}

fn parse_input(input: &str) -> Vec<Color> {
    input.chars()
         .filter(|c| !c.is_whitespace())
         .filter_map(|c| Color::try_from(c).map_err(|e| eprint!("{e}")).ok())
         .collect()
}

pub fn part_one(input: &str) -> Option<u64> {
    None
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
        assert_eq!(result, None);
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
