use std::cmp::Ordering::{self, Less};

use itertools::Itertools;

use crate::defs::Solution;

pub struct Day2Solution {
    input: String,
}

impl Solution<i64, i64> for Day2Solution {
    fn new(input_path: &str) -> Self {
        let input = Self::load_input(input_path);
        Self { input }
    }

    fn get_input(&self) -> &str {
        &self.input
    }

    fn get_part_1_solution(&self) -> i64 {
        self.input
            .chars()
            .map(Color::from_char)
            .fold(
                State {
                    position: Color::Red,
                    travelled: 0,
                },
                |mut a, c| {
                    a.travelled += a.position.dist(&c) as i64;
                    unsafe {
                        a.position = Color::from_num((a.travelled % 6) as u8);
                    }

                    a
                },
            )
            .travelled
    }

    fn get_part_2_solution(&self) -> i64 {
        self.input
            .chars()
            .map(Color::from_char)
            .sorted_by(|a, b| b.cmp(&a))
            .fold(
                State {
                    position: Color::Red,
                    travelled: 0,
                },
                |mut a, c| {
                    a.travelled += a.position.dist(&c) as i64;
                    unsafe {
                        a.position = Color::from_num((a.travelled % 6) as u8);
                    }

                    a
                },
            )
            .travelled
    }
}

impl Day2Solution {}

struct State {
    position: Color,
    travelled: i64,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd)]
#[repr(u8)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

impl Ord for Color {
    fn cmp(&self, other: &Self) -> Ordering {
        match (self, other) {
            (_, _) if self == other => {
                return Ordering::Equal;
            },
            (Self::Red, _) => {
                return Ordering::Greater;
            }
            (_, Self::Red) => {
                return Ordering::Less;
            }
            _ => {
                return self.value().cmp(&other.value());
            }
        }
    }
}

impl Color {
    unsafe fn from_num(n: u8) -> Self {
        return std::mem::transmute(n);
    }

    fn value(&self) -> u8 {
        *self as u8
    }

    fn from_char(c: char) -> Self {
        match c {
            'r' => Self::Red,
            'o' => Self::Orange,
            'y' => Self::Yellow,
            'g' => Self::Green,
            'b' => Self::Blue,
            'v' => Self::Violet,
            _ => unreachable!(),
        }
    }

    fn dist(&self, other: &Self) -> u8 {
        let mut b_mod = other.value();
        let my_val = self.value();
        if b_mod < my_val {
            b_mod += 6;
        } else if self == other {
            return 6;
        }

        b_mod - my_val
    }
}
