use std::collections::{HashMap, VecDeque};
use std::time::Instant;

use aoc_helpers::point2d::Point2d;
use log::{debug, trace};

pub fn solve(file_contents: &str) -> (String, String) {
    let parse_timer = Instant::now();
    let input = parse_input(file_contents);
    debug!("File parse: ({:?})", parse_timer.elapsed());

    let part1_timer = Instant::now();
    let part1 = solve_part_1(&input);
    debug!("Part 1: {} ({:?})", part1, part1_timer.elapsed());

    let part2_timer = Instant::now();
    let part2 = solve_part_2(&input);
    debug!("Part 2: {} ({:?})", part2, part2_timer.elapsed());

    (part1, part2)
}

fn parse_input(file_contents: &str) -> HashMap<String, Instruction> {
    let mut instructions: HashMap<String, Instruction> = HashMap::new();
    for line in file_contents.lines() {
        if line.contains("is at")
            && let Some((left, right)) = line.split_once(" is at ")
            && let Some((x_str, y_str)) = right.split_once(',')
            && let Ok(x) = x_str.parse::<i64>()
            && let Ok(y) = y_str.parse::<i64>() {
            instructions.insert(left.to_string(), Instruction::Value(left.to_string(), Point2d::new(x, y)));
        } else if line.contains("is between")
            && let Some((left, right)) = line.split_once(" is between ")
            && let Some((a, b)) = right.split_once(" and ") {
            instructions.insert(left.to_string(), Instruction::Between(left.to_string(), a.to_string(), b.to_string()));
        } else if line.contains("from")
            && let Some((left, right)) = line.split_once(" is ")
            && let Some((offset, origin)) = right.split_once(" from ")
            && let Some((x_str, y_str)) = offset.split_once(',')
            && let Ok(x) = x_str.parse::<i64>()
            && let Ok(y) = y_str.parse::<i64>() {
            instructions.insert(left.to_string(), Instruction::Offset(left.to_string(), Point2d::new(x, y), origin.to_string()));
        }
    }
    instructions
}

fn solve_part_1(input: &HashMap<String, Instruction>) -> String {
    let mut instructions = input.clone();

    let mut stack: VecDeque<Instruction> = VecDeque::new();
    if let Some(shovel_instruction) = instructions.get("SHOVEL") {
        trace!("Shovel instruction: {shovel_instruction:?}");
        stack.push_front(shovel_instruction.clone());
    }

    while let Some(instruction) = stack.pop_front() {
        debug!("Checking instruction {instruction:?}");
        match &instruction {
            Instruction::Between(out, a, b) => {
                trace!("{out}. Between: {a:?} -> {:?} and {b:?} -> {:?}", instructions.get(a), instructions.get(b));
                // If both values are points then compute, otherwise add non-value instructions to queue
                if let Some(a_instruction) = instructions.get(a) && let Some(b_instruction) = instructions.get(b) {
                    trace!("A: {a_instruction:?}, B: {b_instruction:?}");
                    if let Instruction::Value(_, a_point) = a_instruction && let Instruction::Value(_, b_point) = b_instruction {
                        trace!("Computing point between {a_point} and {b_point}");
                        let midpoint = Point2d::new(i64::midpoint(a_point.x, b_point.x), i64::midpoint(a_point.y, b_point.y));
                        trace!("Midpoint: {midpoint}");
                        instructions.insert(out.clone(), Instruction::Value(out.clone(), midpoint));
                    } else {
                        trace!("One or both instructions are non-value. Adding to queue");
                        stack.push_front(instruction.clone());
                        stack.push_front(a_instruction.clone());
                        stack.push_front(b_instruction.clone());
                    }
                }
            },
            Instruction::Offset(out, offset, origin) => {
                trace!("{out}. Offset {offset} from {origin} -> {:?}", instructions.get(origin));
                // If origin value is a point then compute, otherwise add instruction to queue
                if let Some(origin_instruction) = instructions.get(origin) {
                    trace!("Origin: {origin_instruction:?}");
                    if let Instruction::Value(_, origin_point) = origin_instruction {
                        trace!("Computing offset {offset} from {origin_point}");
                        let offset_point = Point2d::new(origin_point.x + offset.x, origin_point.y + offset.y);
                        trace!("Offset point: {offset_point}");
                        instructions.insert(out.clone(), Instruction::Value(out.clone(), offset_point));
                    } else {
                        trace!("Instruction is non-value. Adding to queue");
                        stack.push_front(instruction.clone());
                        stack.push_front(origin_instruction.clone());
                    }
                }
            },
            Instruction::Value(out, point) => {
                trace!("{out}. Value: {point:?} ignoring");
            }
        }
    }

    if let Some(shovel_instruction) = instructions.get("SHOVEL") {
        trace!("Shovel instruction: {shovel_instruction:?}");
        if let Instruction::Value(_, point) = shovel_instruction {
            return format!("{},{}", point.x, point.y);
        }
    }
    unreachable!();
}

fn solve_part_2(input: &HashMap<String, Instruction>) -> String {
    "Too much math for me".to_string()
}

#[derive(Clone, Debug)]
enum Instruction {
    Value(String, Point2d),
    Offset(String, Point2d, String),
    Between(String, String, String),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let data: [(&str, &str); 1] = [
            ("A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
", "10185,13797"),
        ];

        for (input, expected) in data {
            let input = parse_input(input);
            assert_eq!(solve_part_1(&input), expected);
        }
    }

    #[test]
    #[ignore]
    fn test_part_2() {
        let data: [(&str, &str); 1] = [
            ("A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
X is between F and C
F is at 9960,13817
D is between E and B
", "10185,13797"),
        ];

        for (input, expected) in data {
            let input = parse_input(input);
            assert_eq!(solve_part_2(&input), expected);
        }
    }
}
