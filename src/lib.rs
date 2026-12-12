use std::collections::HashMap;
use std::hash::Hash;
use std::ops::{Add, AddAssign, Mul, Neg, Sub};

pub mod template;

// Use this file to add helper functions and additional modules.
pub fn count_occurrences<I>(items: I) -> HashMap<I::Item, u64>
where
    I: IntoIterator,
    I::Item: Eq + Hash,
{
    let mut counts = HashMap::new();
    for item in items {
        let count = counts.entry(item).or_insert(0);
        *count += 1;
    }
    counts
}

/// Numeric types for (mathematical) vectors
pub trait Scalar:
    Copy
    + PartialOrd
    + Default
    + Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Neg<Output = Self>
{
    fn abs(self) -> Self;
}

/// expose abs
macro_rules! impl_scalar {
    ($($t:ty), *) => {$(
       impl Scalar for $t {
        fn abs(self) -> Self { <$t>::abs(self) }
       }
    )*};
}
impl_scalar!(isize, i64, f64);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub struct Vec2<T> {
    pub x: T,
    pub y: T,
}

impl<T: Scalar> Vec2<T> {
    pub fn new(x: T, y: T) -> Self {
        Self { x, y }
    }

    pub fn rotate_ccw(&self) -> Self {
        Self {
            x: -self.y,
            y: self.x,
        }
    }

    pub fn rotate_cw(&self) -> Self {
        Self {
            x: self.y,
            y: -self.x,
        }
    }
}

impl<T: Scalar> Add for Vec2<T> {
    type Output = Self;
    fn add(self, rhs: Self) -> Self::Output {
        Self::new(self.x + rhs.x, self.y + rhs.y)
    }
}

impl<T: Scalar> AddAssign for Vec2<T> {
    fn add_assign(&mut self, rhs: Self) {
        *self = *self + rhs;
    }
}

impl<T: Scalar> Sub for Vec2<T> {
    type Output = Self;
    fn sub(self, rhs: Self) -> Self::Output {
        Self::new(self.x - rhs.x, self.y - rhs.y)
    }
}
