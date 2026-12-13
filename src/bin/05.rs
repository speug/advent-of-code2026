use std::collections::{HashSet, VecDeque};
use std::str::FromStr;

advent_of_code::solution!(5);

struct Append {
    a: u64,
}

impl Append {
    fn push(&self, state: u64) -> u64 {
        match state {
            0 => self.a,
            _ => state * 10 + self.a,
        }
    }
}
struct Mul {
    a: u64,
}
impl Mul {
    fn push(&self, state: u64) -> u64 {
        self.a * state
    }
}

struct Div {
    a: u64,
}
impl Div {
    fn push(&self, state: u64) -> u64 {
        state / self.a
    }
}

struct Replace {
    a: u64,
    b: u64,
}
impl Replace {
    fn replace(mut x: u64, a: u64, b: u64) -> u64 {
        if x == 0 {
            return if a == 0 { b } else { 0 };
        }
        let (mut out, mut place) = (0, 1);
        while x > 0 {
            let d = x % 10;
            out += if d == a { b } else { d } * place;
            place *= 10;
            x /= 10;
        }
        out
    }

    fn push(&self, state: u64) -> u64 {
        Replace::replace(state, self.a, self.b)
    }
}

struct Octal {}
impl Octal {
    fn to_octal(mut x: u64) -> u64 {
        let (mut out, mut place) = (0, 1);
        while x > 0 {
            out += (x % 8) * place;
            place *= 10;
            x /= 8;
        }
        out
    }

    fn push(&self, state: u64) -> u64 {
        Octal::to_octal(state)
    }
}

struct Backspace {}
impl Backspace {
    fn push(&self, state: u64) -> u64 {
        state / 10
    }
}

enum Button {
    Append(Append),
    Mul(Mul),
    Div(Div),
    Replace(Replace),
    Octal(Octal),
    Backspace(Backspace),
}

impl Button {
    fn push(&self, state: u64) -> u64 {
        match self {
            Button::Append(a) => a.push(state),
            Button::Mul(m) => m.push(state),
            Button::Div(d) => d.push(state),
            Button::Replace(r) => r.push(state),
            Button::Octal(o) => o.push(state),
            Button::Backspace(b) => b.push(state),
        }
    }
}

impl FromStr for Button {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inner = s
            .strip_prefix('[')
            .and_then(|t| t.strip_suffix(']'))
            .ok_or_else(|| format!("not a button {s}"))?;
        let num = |t: &str| t.parse::<u64>().map_err(|e| format!("{s}: {e}"));

        if inner == "oct" {
            Ok(Button::Octal(Octal {}))
        } else if inner == "bksp" {
            Ok(Button::Backspace(Backspace {}))
        } else if let Some(n) = inner.strip_prefix('*') {
            Ok(Button::Mul(Mul { a: num(n)? }))
        } else if let Some(n) = inner.strip_prefix('/') {
            Ok(Button::Div(Div { a: num(n)? }))
        } else if let Some((a, b)) = inner.split_once("->") {
            Ok(Button::Replace(Replace {
                a: num(a)?,
                b: num(b)?,
            }))
        } else {
            Ok(Button::Append(Append { a: num(inner)? }))
        }
    }
}

fn bfs(buttons: &[Button], max_depth: usize) -> Vec<u64> {
    let mut visited = HashSet::new();
    let mut q = VecDeque::new();
    // queue contains a tuple (state, depth)

    q.push_back((0, 0));
    visited.insert(0);
    while let Some((state, depth)) = q.pop_front() {
        if depth >= max_depth {
            break;
        }
        buttons.iter().for_each(|button| {
            let new_state = button.push(state);
            if visited.insert(new_state) {
                q.push_back((new_state, depth + 1));
            }
        });
    }
    visited.into_iter().collect::<Vec<u64>>()
}

fn parse_input(input: &str) -> Option<Vec<Button>> {
    input
        .split_whitespace()
        .map(str::parse)
        .collect::<Result<_, _>>()
        .ok()
}

pub fn part_one(input: &str) -> Option<u64> {
    let buttons: Vec<Button> = parse_input(input)?;
    let states_reachable = bfs(&buttons, 3);
    Some(states_reachable.iter().sum())
}

fn bfs_limited_display(buttons: &[Button], max_state: u64) -> Vec<u64> {
    let mut visited = HashSet::new();
    let mut q = VecDeque::new();
    // queue contains states

    q.push_back(0);
    visited.insert(0);
    while let Some(state) = q.pop_front() {
        buttons.iter().for_each(|button| {
            let new_state = button.push(state);
            if new_state <= max_state && visited.insert(new_state) {
                q.push_back(new_state);
            }
        });
    }
    visited.into_iter().collect::<Vec<u64>>()
}

pub fn part_two(input: &str) -> Option<u64> {
    let buttons: Vec<Button> = parse_input(input)?;
    let states_reachable = bfs_limited_display(&buttons, 9999);
    Some(states_reachable.iter().sum())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Pushes each button in order, starting from `start`, and returns the final display value.
    fn press_all(start: u64, buttons: &[&Button]) -> u64 {
        buttons.iter().fold(start, |state, b| b.push(state))
    }

    // ---- Individual buttons, using the examples from the puzzle text ----

    #[test]
    fn append_replaces_zero_then_appends() {
        let b = Button::Append(Append { a: 3 });
        assert_eq!(b.push(0), 3);
        assert_eq!(b.push(3), 33);
    }

    #[test]
    fn multiply() {
        let b = Button::Mul(Mul { a: 11 });
        assert_eq!(b.push(0), 0);
        assert_eq!(b.push(123), 1353);
    }

    #[test]
    fn divide_rounds_down() {
        let b = Button::Div(Div { a: 7 });
        assert_eq!(b.push(118), 16);
        assert_eq!(b.push(16), 2);
    }

    #[test]
    fn replace_digits() {
        let one_to_eight = Button::Replace(Replace { a: 1, b: 8 });
        assert_eq!(one_to_eight.push(101), 808);
        let zero_to_eight = Button::Replace(Replace { a: 0, b: 8 });
        assert_eq!(zero_to_eight.push(0), 8);
    }

    #[test]
    fn replace_without_match_is_unchanged() {
        let b = Button::Replace(Replace { a: 7, b: 3 });
        assert_eq!(b.push(1234), 1234);
    }

    #[test]
    fn replace_into_leading_zeros() {
        // Not in the puzzle examples: "101" with [1->0] gives "000", which is the number 0.
        let b = Button::Replace(Replace { a: 1, b: 0 });
        assert_eq!(b.push(101), 0);
        assert_eq!(b.push(12), 2);
    }

    #[test]
    fn octal() {
        let b = Button::Octal(Octal {});
        assert_eq!(b.push(123), 173);
        assert_eq!(b.push(173), 255);
        assert_eq!(b.push(0), 0);
        assert_eq!(b.push(8), 10);
    }

    #[test]
    fn backspace() {
        let b = Button::Backspace(Backspace {});
        assert_eq!(b.push(26), 2);
        assert_eq!(b.push(2), 0);
        assert_eq!(b.push(0), 0);
    }

    // ---- Button sequences from the part one example ----

    #[test]
    fn example_sequences() {
        // [9] [*9] [/2] [1->9] [oct] [bksp]
        let nine = Button::Append(Append { a: 9 });
        let mul9 = Button::Mul(Mul { a: 9 });
        let div2 = Button::Div(Div { a: 2 });
        let rep19 = Button::Replace(Replace { a: 1, b: 9 });
        let oct = Button::Octal(Octal {});
        let bksp = Button::Backspace(Backspace {});

        let cases: &[(u64, &[&Button])] = &[
            (0, &[]),
            (1, &[&nine, &oct, &bksp]),
            (2, &[&nine, &div2, &div2]),
            (4, &[&nine, &div2]),
            (5, &[&nine, &oct, &div2]),
            (8, &[&nine, &mul9, &bksp]),
            (9, &[&nine]),
            (11, &[&nine, &oct]),
            (13, &[&nine, &oct, &oct]),
            (36, &[&nine, &div2, &mul9]),
            (40, &[&nine, &mul9, &div2]),
            (49, &[&nine, &nine, &div2]),
            (81, &[&nine, &mul9]),
            (89, &[&nine, &mul9, &rep19]),
            (99, &[&nine, &nine]),
            (119, &[&nine, &oct, &nine]),
            (121, &[&nine, &mul9, &oct]),
            (143, &[&nine, &nine, &oct]),
            (729, &[&nine, &mul9, &mul9]),
            (819, &[&nine, &mul9, &nine]),
            (891, &[&nine, &nine, &mul9]),
            (999, &[&nine, &nine, &nine]),
        ];
        for (expected, buttons) in cases {
            assert_eq!(press_all(0, buttons), *expected, "sequence for {expected}");
        }
    }

    // ---- Part one: everything reachable in at most three presses ----

    const EXAMPLE_INPUT: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

    /// The distinct numbers listed in the part one example.
    const EXAMPLE_REACHABLE: &[u64] = &[
        0, 1, 2, 4, 5, 8, 9, 11, 13, 36, 40, 49, 81, 89, 99, 119, 121, 143, 729, 819, 891, 999,
    ];

    /// The example's buttons: [9] [*9] [/2] [1->9] [oct] [bksp]
    fn example_buttons() -> Vec<Button> {
        vec![
            Button::Append(Append { a: 9 }),
            Button::Mul(Mul { a: 9 }),
            Button::Div(Div { a: 2 }),
            Button::Replace(Replace { a: 1, b: 9 }),
            Button::Octal(Octal {}),
            Button::Backspace(Backspace {}),
        ]
    }

    #[test]
    fn bfs_example_reachable_set() {
        let mut reached = bfs(&example_buttons(), 3);
        reached.sort_unstable();
        assert_eq!(reached, EXAMPLE_REACHABLE);
    }

    #[test]
    fn bfs_example_sum() {
        let sum: u64 = bfs(&example_buttons(), 3).iter().sum();
        assert_eq!(sum, 4268);
    }

    #[test]
    fn bfs_zero_presses_only_reaches_zero() {
        assert_eq!(bfs(&example_buttons(), 0), vec![0]);
    }

    #[test]
    fn bfs_one_press() {
        // From 0: [9]->9, [*9]->0, [/2]->0, [1->9]->0, [oct]->0, [bksp]->0
        let mut reached = bfs(&example_buttons(), 1);
        reached.sort_unstable();
        assert_eq!(reached, vec![0, 9]);
    }

    #[test]
    fn bfs_two_presses() {
        // From 9: [9]->99, [*9]->81, [/2]->4, [1->9]->9, [oct]->11, [bksp]->0
        let mut reached = bfs(&example_buttons(), 2);
        reached.sort_unstable();
        assert_eq!(reached, vec![0, 4, 9, 11, 81, 99]);
    }

    #[test]
    fn part_one_example() {
        assert_eq!(part_one(EXAMPLE_INPUT), Some(4268));
    }

    #[test]
    fn test_part_two() {
        assert_eq!(part_two(EXAMPLE_INPUT), Some(35332647));
    }
}
