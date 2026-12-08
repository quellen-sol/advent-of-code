use crate::{
    defs::Solution,
    utils::grid::{Grid, GridCreationItem},
};

pub struct Day3Solution {
    input: String,
    grid: Grid<GridChar>,
}

impl Solution<i64, i64> for Day3Solution {
    fn new(input_path: &str) -> Self {
        let input = Self::load_input(input_path);
        let grid = Self::make_grid(&input);
        Self { input, grid }
    }

    fn get_input(&self) -> &str {
        &self.input
    }

    fn get_part_1_solution(&self) -> i64 {
        let mut total_squares = 0;
        for c in self.grid.scan() {
            if matches!(c.value, GridChar::Empty) {
                continue;
            }

            let y_bound = self.grid.num_rows() as isize - c.y - 1;
            let x_bound = self.grid.num_columns() as isize - c.x - 1;
            let square_size_bound = x_bound.min(y_bound);

            for i in 1..=square_size_bound {
                if self.grid.iter_square_corners(c.position(), i).all(|n| n.is_some_and(|v| matches!(v.value, GridChar::Pound))) {
                    total_squares += 1;
                }
            }
        }

        total_squares
    }

    fn get_part_2_solution(&self) -> i64 {
        todo!()
    }
}

impl Day3Solution {
    fn make_grid(input: &str) -> Grid<GridChar> {
        let creation_iter = input.chars().map(|c| {
            if c == '\n' {
                GridCreationItem::Break
            } else {
                let ch = match c {
                    '.' => GridChar::Empty,
                    '#' => GridChar::Pound,
                    _ => {
                        unreachable!()
                    }
                };
                GridCreationItem::Item(ch)
            }
        });

        Grid::from_iter(creation_iter)
    }
}

#[derive(PartialEq, Eq)]
enum GridChar {
    Empty,
    Pound,
}
