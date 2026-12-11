use crate::defs::Solution;

pub struct Day8Solution {
    input: String,
}

impl Solution<String, String> for Day8Solution {
    fn new(input_path: &str) -> Self {
        let input = Self::load_input(input_path);
        Self { input }
    }

    fn get_input(&self) -> &str {
        &self.input
    }

    fn get_part_1_solution(&self) -> String {
        let input = ParsedInput::from(&self.input);

        let mut pass_str = String::from(input.seed);

        let mut curr_idx = 0;
        let mut curr_itvl = 1;
        while pass_str.len() < input.start + input.len {
            let slice = &pass_str[curr_idx..(curr_idx + curr_itvl)];
            pass_str.push_str(&slice.chars().rev().collect::<String>());
            curr_idx += 1;
            curr_itvl += 1;
        }

        let pass_start_idx = (input.start - 1);
        let pass_end_idx = pass_start_idx + input.len;
        let password = &pass_str[pass_start_idx..pass_end_idx];

        password.to_string()
    }

    fn get_part_2_solution(&self) -> String {
        // let mut input = ParsedInput::from(&self.input);
        // input.start += 100000000000000;

        // let mut pass_str = String::from(input.seed);

        // let mut curr_idx = 0;
        // let mut curr_itvl = 1;
        // while curr_itvl < 10 {
        //     let slice = &pass_str[curr_idx..(curr_idx + curr_itvl)];
        //     pass_str.push_str(&slice.chars().rev().collect::<String>());
        //     curr_idx += 1;
        //     curr_itvl += 1;
        // }

        // let io = indicies_of(&pass_str, 'n');
        // let diffs = vec_differences(&io);
        // println!("{:?}", io);
        // // println!("{:?}", diffs);

        // let io = indicies_of(&pass_str, 'c');
        // let diffs = vec_differences(&io);
        // println!("{:?}", io);
        // // println!("{:?}", diffs);

        // let io = indicies_of(&pass_str, 't');
        // let diffs = vec_differences(&io);
        // println!("{:?}", io);
        // // println!("{:?}", diffs);

        // let io = indicies_of(&pass_str, 'd');
        // let diffs = vec_differences(&io);
        // println!("{:?}", io);
        // // println!("{:?}", diffs);

        // let io = indicies_of(&pass_str, 'e');
        // let diffs = vec_differences(&io);
        // println!("{:?}", io);
        // // println!("{:?}", diffs);

        todo!()
    }
}

impl Day8Solution {}

fn indicies_of(s: &str, c: char) -> Vec<usize> {
    s.chars().enumerate().filter_map(|(i,s_c)| {
        if s_c == c {
            return Some(i + 1);
        }

        None
    }).collect()
}

fn vec_differences(v: &[usize]) -> Vec<usize> {
    v.windows(2).map(|w| w[1] - w[0]).collect()
}

struct ParsedInput {
    seed: String,
    start: usize,
    len: usize,
}

impl From<&String> for ParsedInput {
    fn from(value: &String) -> Self {
        let mut lines = value.lines();
        let seed_line = lines.next().unwrap();
        let seed = seed_line.split(' ').skip(1).next().unwrap();
        let start_line = lines.next().unwrap();
        let start = start_line
            .split(' ')
            .skip(2)
            .next()
            .unwrap()
            .parse()
            .unwrap();
        let len_line = lines.next().unwrap();
        let len = len_line.split(' ').skip(2).next().unwrap().parse().unwrap();

        Self {
            seed: seed.to_string(),
            start,
            len,
        }
    }
}
