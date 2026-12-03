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
        let mut depth = 0;
        let mut dist = 0;
        for line in self.get_lines().map(Self::parse_line) {
            match line {
                Command::Down(d) => {
                    depth += d;
                }
                Command::Forward(d) => {
                    dist += d;
                }
                Command::Up(d) => {
                    depth -= d;
                }
            }
        }

        depth * dist
    }

    fn get_part_2_solution(&self) -> i64 {
        let mut depth = 0;
        let mut aim = 0;
        let mut dist = 0;
        for line in self.get_lines().map(Self::parse_line) {
            match line {
                Command::Down(d) => {
                    aim += d;
                }
                Command::Forward(d) => {
                    dist += d;
                    depth += d * aim;
                }
                Command::Up(d) => {
                    aim -= d;
                }
            }
        }

        depth * dist
    }
}

impl Day2Solution {
    fn parse_line(line: &str) -> Command {
        let mut s = line.split(' ');
        let cmd = s.next().unwrap();
        match cmd {
            "forward" => Command::Forward(s.next().unwrap().parse().unwrap()),
            "up" => Command::Up(s.next().unwrap().parse().unwrap()),
            "down" => Command::Down(s.next().unwrap().parse().unwrap()),
            _ => unreachable!("no other cmd type"),
        }
    }
}

enum Command {
    Forward(i64),
    Up(i64),
    Down(i64),
}
