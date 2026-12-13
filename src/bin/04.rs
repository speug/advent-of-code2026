use crate::Color::{Blue, Green, Orange, Red, Unknown, Violet, Yellow};
use std::fmt;
advent_of_code::solution!(4);

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Color {
    Red = 0,
    Orange = 1,
    Yellow = 2,
    Green = 3,
    Blue = 4,
    Violet = 5,
    Unknown = 6,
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
            '?' => Ok(Unknown),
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
            Unknown => write!(f, "UNKNOWN"),
        }
    }
}

fn parse_input(input: &str) -> Result<Vec<Vec<Color>>, ColorError> {
    let mut out = Vec::new();
    for line in input.lines() {
        out.push(
            line.trim()
                .chars()
                .map(Color::try_from)
                .collect::<Result<Vec<_>, _>>()?,
        );
    }
    Ok(out)
}

fn minimum_instruction_length(barcode: &[Color]) -> u64 {
    for l in 1..=barcode.len() {
        let mut instruction = vec![Color::Unknown; l];
        let mut all_checked = true;
        for (i, color) in barcode.iter().enumerate() {
            if *color != Color::Unknown {
                let ins_idx = i % l;
                let ins_color_at_idx = instruction[ins_idx];
                if ins_color_at_idx != Color::Unknown && ins_color_at_idx != *color {
                    all_checked = false;
                    break;
                } else {
                    instruction[ins_idx] = *color;
                }
            }
        }
        if all_checked {
            return l as u64;
        }
    }

    barcode.len() as u64
}

pub fn part_one(input: &str) -> Option<u64> {
    let barcodes = parse_input(input).ok()?;
    let mut out = 0;
    for barcode in barcodes {
        out += minimum_instruction_length(&barcode);
    }
    Some(out)
}

pub fn part_two(input: &str) -> Option<u64> {
    let barcode = parse_input(input)
        .ok()?
        .into_iter()
        .flatten()
        .collect::<Vec<Color>>();
    Some(minimum_instruction_length(&barcode))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }

    /// Each example barcode from the part one puzzle text, with its minimum instruction count.
    const PART_ONE_BARCODES: &[(&str, u64)] = &[
        ("rgbrgbrgbr", 3),
        ("?rv", 2),
        ("o??v???y", 5),
        ("??bg?v??", 4),
        ("??b?????", 1),
        ("???", 1),
    ];

    #[test]
    fn test_part_one_each_barcode() {
        for (barcode, expected) in PART_ONE_BARCODES {
            assert_eq!(part_one(barcode), Some(*expected), "barcode: {barcode}");
        }
    }

    #[test]
    fn test_part_one_full_example() {
        let input = PART_ONE_BARCODES
            .iter()
            .map(|(barcode, _)| *barcode)
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(part_one(&input), Some(16));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, None);
    }
}
