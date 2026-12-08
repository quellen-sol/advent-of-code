use std::str::FromStr;

use anyhow::Context;
use itertools::Itertools;

use crate::defs::Solution;

pub struct Day5Solution {
    input: String,
}

impl Solution<i64, i64> for Day5Solution {
    fn new(input_path: &str) -> Self {
        let input = Self::load_input(input_path);
        Self { input }
    }

    fn get_input(&self) -> &str {
        &self.input
    }

    fn get_part_1_solution(&self) -> i64 {
        let buttons = self
            .input
            .split(' ')
            .map(ButtonOperation::from_str)
            .collect::<Result<Vec<_>, _>>()
            .unwrap();

        (0..=3)
            .flat_map(|k| std::iter::repeat_n(buttons.iter(), k).multi_cartesian_product())
            .map(|combo| {
                let mut state = ScreenState::new(false);
                for op in combo {
                    state.apply_button_op(op);
                }

                state.state
            })
            .unique()
            .sum()
    }

    fn get_part_2_solution(&self) -> i64 {
        todo!()
    }
}

impl Day5Solution {}

struct ScreenState {
    state: i64,
    is_part_2: bool,
}

impl ScreenState {
    fn new(is_part_2: bool) -> Self {
        Self { state: 0, is_part_2 }
    }

    fn is_zero(&self) -> bool {
        self.state == 0
    }

    fn apply_button_op(&mut self, op: &ButtonOperation) {
        let old_state = self.state;

        match op {
            ButtonOperation::Backspace => {
                if self.is_zero() {
                    return;
                }

                if self.state < 10 {
                    self.state = 0;
                } else {
                    self.state /= 10;
                }
            }
            ButtonOperation::Replace(a, b) => {
                self.state = self
                    .state
                    .to_string()
                    .replace(&a.to_string(), &b.to_string())
                    .parse()
                    .unwrap();
            }
            ButtonOperation::Octal => {
                // Prob not the most efficient but whatevs
                self.state = format!("{:o}", self.state).parse().unwrap();
            }
            ButtonOperation::Div(divisor) => {
                if self.is_zero() {
                    return;
                }

                self.state /= (*divisor) as i64;
            }
            ButtonOperation::Mult(mult) => {
                if self.is_zero() {
                    return;
                }

                self.state *= (*mult) as i64
            }
            ButtonOperation::NumberOnly(num) => {
                if self.is_zero() {
                    self.state = *num as i64;
                } else {
                    self.state = (self.state * 10) + (*num as i64);
                }
            }
        }

        if self.is_part_2 && (self.state as f64).log10() >= 4.0 {
            self.state = old_state;
        }
    }
}

enum ButtonOperation {
    NumberOnly(u8),
    Mult(u8),
    Div(u8),
    /**
     * Replaces .0 with .1
     */
    Replace(u8, u8),
    Octal,
    Backspace,
}

impl FromStr for ButtonOperation {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inner_slice = s
            .get(1..(s.len() - 1))
            .context("nothing in between brackets")?;
        match inner_slice {
            "oct" => {
                return Ok(Self::Octal);
            }
            "bksp" => {
                return Ok(Self::Backspace);
            }
            other if other.starts_with("*") => {
                return Ok(Self::Mult(
                    other.get(1..).context("nothing after *?")?.parse()?,
                ))
            }
            other if other.starts_with("/") => {
                return Ok(Self::Div(
                    other.get(1..).context("nothing after *?")?.parse()?,
                ))
            }
            other => {
                // Must be "%d" or "%d->%d"
                let mut char_iter = other.chars();
                let curr = char_iter.next().context("Nothing?")?;
                let first = curr
                    .to_digit(10)
                    .context("Could not convert first to digit")? as u8;

                // Skip over "->"
                char_iter.next();
                char_iter.next();

                let second = char_iter
                    .next()
                    .map(|c| {
                        c.to_digit(10)
                            .map(|d| d as u8)
                            .context("Could not convert char {c} to digit")
                    })
                    .transpose()?;

                match (first, second) {
                    (first, None) => {
                        return Ok(Self::NumberOnly(first));
                    }
                    (first, Some(second)) => return Ok(Self::Replace(first, second)),
                }
            }
        }

        Ok(Self::Backspace)
    }
}

#[cfg(test)]
mod tests {
    use crate::years::y2026::solutions::day_5::{ButtonOperation, ScreenState};

    fn input() -> String {
        "[9] [*9] [/2] [1->9] [oct] [bksp]".into()
    }

    #[test]
    fn number_only() {
        let op = ButtonOperation::NumberOnly(2);
        let mut state = ScreenState::new(false);

        state.apply_button_op(&op);
        assert_eq!(state.state, 2);

        state.apply_button_op(&op);
        assert_eq!(state.state, 22);

        state.apply_button_op(&op);
        assert_eq!(state.state, 222);
    }

    #[test]
    fn mult() {
        let op = ButtonOperation::Mult(2);
        let mut state = ScreenState::new(false);

        state.apply_button_op(&op);
        assert_eq!(state.state, 0);

        state.state = 2;
        state.apply_button_op(&op);
        assert_eq!(state.state, 4);

        state.apply_button_op(&op);
        assert_eq!(state.state, 8);
    }

    #[test]
    fn div() {
        let op = ButtonOperation::Div(2);
        let mut state = ScreenState::new(false);

        state.apply_button_op(&op);
        assert_eq!(state.state, 0);

        state.state = 15;
        state.apply_button_op(&op);
        assert_eq!(state.state, 7);

        state.apply_button_op(&op);
        assert_eq!(state.state, 3);
    }

    #[test]
    fn oct() {
        let op = ButtonOperation::Octal;
        let mut state = ScreenState::new(false);

        state.apply_button_op(&op);
        assert_eq!(state.state, 0);

        state.state = 15;
        state.apply_button_op(&op);
        assert_eq!(state.state, 17);

        state.apply_button_op(&op);
        assert_eq!(state.state, 21);
    }

    #[test]
    fn bksp() {
        let op = ButtonOperation::Backspace;
        let mut state = ScreenState::new(false);

        state.apply_button_op(&op);
        assert_eq!(state.state, 0);

        state.state = 15;
        state.apply_button_op(&op);
        assert_eq!(state.state, 1);

        state.apply_button_op(&op);
        assert_eq!(state.state, 0);
    }

    #[test]
    fn replace() {
        let op = ButtonOperation::Replace(1, 2);
        let mut state = ScreenState::new(false);

        state.apply_button_op(&op);
        assert_eq!(state.state, 0);

        state.state = 15;
        state.apply_button_op(&op);
        assert_eq!(state.state, 25);

        state.apply_button_op(&op);
        assert_eq!(state.state, 25);

        state.state = 21;
        state.apply_button_op(&op);
        assert_eq!(state.state, 22);
    }
}
