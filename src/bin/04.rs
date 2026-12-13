use crate::Color::{Blue, Green, Orange, Red, Violet, Yellow};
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
                    "color {c} is not a valid barcode color: must be one of roygbv or ?"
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

fn parse_input(input: &str) -> Result<Vec<Vec<Option<Color>>>, ColorError> {
    input
        .lines()
        .map(|line| {
            line.trim()
                .chars()
                .map(|c| match c {
                    '?' => Ok(None),
                    c => Color::try_from(c).map(Some),
                })
                .collect()
        })
        .collect()
}

fn fits(barcode: &[Option<Color>], l: usize) -> bool {
    let mut instruction = vec![None; l];
    for (i, color) in barcode.iter().enumerate() {
        let Some(color) = color else { continue };
        match instruction[i % l] {
            None => instruction[i % l] = Some(color),
            Some(c) if c != color => return false,
            _ => {}
        }
    }
    true
}

fn minimum_instruction_length(barcode: &[Option<Color>]) -> u64 {
    (1..=barcode.len())
        .find(|&l| fits(barcode, l))
        .unwrap_or(barcode.len()) as u64
}

pub fn part_one(input: &str) -> Option<u64> {
    let barcodes = parse_input(input).ok()?;
    Some(barcodes.iter().map(|b| minimum_instruction_length(b)).sum())
}

pub fn part_two(input: &str) -> Option<u64> {
    let barcode = parse_input(input)
        .ok()?
        .into_iter()
        .flatten()
        .collect::<Vec<Option<Color>>>();
    Some(minimum_instruction_length(&barcode))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(31));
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
        assert_eq!(result, Some(16));
    }
}
