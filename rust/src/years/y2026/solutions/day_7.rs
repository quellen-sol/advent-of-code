use std::collections::{HashMap, VecDeque};

use crate::defs::Solution;

pub struct Day7Solution {
    input: String,
}

impl Solution<String, String> for Day7Solution {
    fn new(input_path: &str) -> Self {
        let input = Self::load_input(input_path);
        Self { input }
    }

    fn get_input(&self) -> &str {
        &self.input
    }

    fn get_part_1_solution(&self) -> String {
        let mut point_map: PointMap = self.get_lines().map(parse_line).collect();

        let shov_pos = find_point_coords(&mut point_map, "SHOVEL");
        return format!("{},{}", shov_pos.0, shov_pos.1);
    }

    fn get_part_2_solution(&self) -> String {
        todo!()
    }
}

impl Day7Solution {}

type PointMap<'a> = HashMap<Point<'a>, PointCoord<'a>>;

fn find_point_coords<'a>(p_m: &mut PointMap<'a>, looking_for: &str) -> (isize, isize) {
    let mut stack = Vec::new();
    stack.push(looking_for);

    while stack.len() > 0 {
        let item = stack.pop().unwrap();
        match p_m.get(item).unwrap() {
            PointCoord::Known(x, y) if item == looking_for => return (*x, *y),
            PointCoord::Between(a, b) => {
                match (p_m.get(a), p_m.get(b)) {
                    (Some(PointCoord::Known(a_x, a_y)), Some(PointCoord::Known(b_x, b_y))) => {
                        let (x, y) = get_midpoint(*a_x, *a_y, *b_x, *b_y);
                        let item_ref = p_m.get_mut(item).unwrap();
                        *item_ref = PointCoord::Known(x, y);
                    }
                    (Some(_), Some(_)) => {
                        // Put this back on stack, so we can see if it's resolved from just these two
                        stack.push(item);
                        // One is not resolved yet. Add to stack
                        stack.push(a);
                        stack.push(b);
                    }
                    _ => {
                        // One is None, not possible
                        unreachable!(
                            "a between point ({} or {}) is not present in the map...",
                            a, b
                        );
                    }
                }
            }
            PointCoord::DistFrom(p, offset) => {
                let (x, y) = {
                    let p_coord = p_m.get(p).unwrap();
                    match p_coord {
                        PointCoord::Known(x, y) => (x + offset.0, y + offset.1),
                        _ => {
                            // Put back `item`. We need to resolve p first
                            stack.push(item);
                            stack.push(p);
                            continue;
                        }
                    }
                };

                *p_m.get_mut(item).unwrap() = PointCoord::Known(x, y);
            }
            PointCoord::Known(_, _) => {
                // Not SHOVEL, but we don't care
                continue;
            }
        }
    }

    let PointCoord::Known(x, y) = p_m.get(looking_for).unwrap() else {
        unreachable!("Couldn't resolve {looking_for}?");
    };

    (*x, *y)
}

fn get_midpoint(a_x: isize, a_y: isize, b_x: isize, b_y: isize) -> (isize, isize) {
    ((a_x + b_x) / 2, (a_y + b_y) / 2)
}

fn parse_line<'a>(line: &'a str) -> (Point<'a>, PointCoord<'a>) {
    let mut s = line.split(' ');
    let point = s.next().unwrap();
    // skip 'is'
    s.next();
    match s.next().unwrap() {
        "at" => {
            // Known
            let (x, y) = parse_coords(s.next().unwrap());
            (point, PointCoord::Known(x, y))
        }
        "between" => {
            // Between
            let p_a = s.next().unwrap();
            // Skip "and"
            s.next();
            let p_b = s.next().unwrap();

            (point, PointCoord::Between(p_a, p_b))
        }
        offset => {
            // +-X, +-Y from
            let (x, y) = parse_coords(offset);
            // Skip "from"
            s.next().unwrap();
            (point, PointCoord::DistFrom(s.next().unwrap(), (x, y)))
        }
    }
}

fn parse_coords(coords: &str) -> (isize, isize) {
    let mut s = coords.split(',').map(|v| v.parse().unwrap());
    (s.next().unwrap(), s.next().unwrap())
}

type Point<'a> = &'a str;

#[derive(Debug)]
enum PointCoord<'a> {
    Known(isize, isize),
    DistFrom(Point<'a>, (isize, isize)),
    Between(Point<'a>, Point<'a>),
}

impl<'a> PointCoord<'a> {}
