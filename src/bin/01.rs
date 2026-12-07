use std::collections::HashMap;

advent_of_code::solution!(1);

fn parse_input(input: &str) -> Vec<u64> {
    let mut ids = Vec::new();
    for s in input.lines() {
        let id: u64 = s.parse().expect("Not a number!");
        ids.push(id);
    }
    ids
}

fn counts_sorted(ids: Vec<u64>) -> Vec<(u64, i64)> {
    let mut id_counts = HashMap::new();
    for id in ids {
        let count = id_counts.entry(id).or_insert(0);
        *count += 1;
    }
    let mut count_vec: Vec<_> = id_counts.into_iter().collect();
    count_vec.sort_by(|a, b| b.1.cmp(&a.1));
    count_vec
}

pub fn part_one(input: &str) -> Option<u64> {
    let ids = parse_input(input);
    let count_vec = counts_sorted(ids);
    Some(
        count_vec.iter().take(3).map(|x| x.0).product()
    )
}

pub fn part_two(input: &str) -> Option<u64> {
    let ids = parse_input(input);
    let count_vec = counts_sorted(ids);
    Some(
        count_vec.iter().rev().take(3).map(|x| x.0).product()
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
