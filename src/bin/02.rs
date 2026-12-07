use std::{ffi::os_str::Display, fmt};

use crate::Color::{Blue, Green, Orange, Red, Violet, Yellow};

advent_of_code::solution!(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet
}


#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Waypoint {
    color: Color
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
            'r' => Ok(Self { color: Red }),
            'o' => Ok(Self { color: Orange }),
            'y' => Ok(Self { color: Yellow }),
            'g' => Ok(Self { color: Green }),
            'b' => Ok(Self { color: Blue}),
            'v' => Ok(Self { color: Violet }),
            other => Err(ColorError::InvalidColor(other))
        }
    }
}

impl Waypoint {
    pub fn distance_to(&self, c: Color) {

    }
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
