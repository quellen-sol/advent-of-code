use std::collections::HashSet;

use crate::{defs::Solution, utils::strings::StringChunksIter};

pub struct Day4Solution {
    input: String,
}

impl Solution<i64, i64> for Day4Solution {
    fn new(input_path: &str) -> Self {
        let input = Self::load_input(input_path);
        Self { input }
    }

    fn get_input(&self) -> &str {
        &self.input
    }

    fn get_part_1_solution(&self) -> i64 {
        let mut total_ix = 0;
        for barcode in self.get_lines() {
            let all_colors_present = barcode
                .chars()
                .filter(|c| *c != '?')
                .collect::<HashSet<char>>();

            if all_colors_present.len() <= 1 {
                total_ix += 1;
                continue;
            }

            let min_len = all_colors_present.len().max(1);

            for i in min_len..=barcode.len() {
                let Some(pool) = make_slot_pool(barcode, &all_colors_present, i) else {
                    continue;
                };

                total_ix += i as i64;
                break;
            }
        }

        total_ix
    }

    fn get_part_2_solution(&self) -> i64 {
        let mut total_ix = 0;
        let barcode = &self.input.replace("\n", "");
        let all_colors_present = barcode
            .chars()
            .filter(|c| *c != '?')
            .collect::<HashSet<char>>();

        if all_colors_present.len() <= 1 {
            total_ix += 1;
            return 1;
        }

        let min_len = all_colors_present.len().max(1);

        for i in min_len..=barcode.len() {
            let Some(pool) = make_slot_pool(barcode, &all_colors_present, i) else {
                continue;
            };

            total_ix += i as i64;
            break;
        }

        total_ix
    }
}

impl Day4Solution {}

#[derive(Debug)]
struct Pool {
    possibilities: Vec<Vec<char>>,
}

impl Pool {
    fn new() -> Self {
        Self {
            possibilities: Vec::new(),
        }
    }
}

struct PoolComboIter<'a> {
    indicies: Vec<usize>,
    first_iter: bool,
    pool_ref: &'a Pool,
}

impl<'a> PoolComboIter<'a> {
    fn new(pool: &'a Pool) -> Self {
        Self {
            pool_ref: pool,
            first_iter: true,
            indicies: pool.possibilities.iter().map(|_| 0).collect(),
        }
    }
}

impl<'a> Iterator for PoolComboIter<'a> {
    type Item = String;

    fn next(&mut self) -> Option<Self::Item> {
        let mut carry_idx = 0;
        loop {
            self.indicies[carry_idx] = (self.indicies[carry_idx] + 1)
                % self.pool_ref.possibilities[self.indicies[carry_idx]].len();

            if self.indicies[carry_idx] != 0 {
                break;
            } else {
                carry_idx += 1;
            }
        }

        if !self.first_iter && self.indicies.iter().all(|i| *i == 0) {
            return None;
        } else if self.first_iter {
            self.first_iter = false;
        }

        let mut s = String::new();
        for (i, idx) in self.indicies.iter().enumerate() {
            s.push(self.pool_ref.possibilities[i][*idx]);
        }

        Some(s)
    }
}

fn make_slot_pool(barcode: &str, all_colors_present: &HashSet<char>, size: usize) -> Option<Pool> {
    let mut pool = Pool::new();

    for (i, chunk) in StringChunksIter::new(barcode, size).enumerate() {
        for (j, c) in chunk.chars().enumerate() {
            let actual_idx = i * size + j;
            match (c, pool.possibilities.get_mut(j)) {
                ('?', None) => {
                    pool.possibilities
                        .push(all_colors_present.clone().into_iter().collect());
                }
                ('?', Some(poss)) => {
                    continue;
                }
                (color, None) => {
                    pool.possibilities.push(vec![color]);
                }
                (color, Some(poss)) => {
                    poss.retain(|v| *v == color);
                    if poss.len() == 0 {
                        return None;
                    }
                }
            }
        }
    }

    Some(pool)
}
