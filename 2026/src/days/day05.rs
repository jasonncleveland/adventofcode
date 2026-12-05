use std::collections::{HashSet, VecDeque};
use std::time::Instant;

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

    (part1.to_string(), part2.to_string())
}

fn parse_input(file_contents: &str) -> Vec<Instruction> {
    let mut instructions: Vec<Instruction> = Vec::new();
    for operation in file_contents.trim_start_matches('[').trim_end_matches(']').split("] [") {
        if operation.contains("->")
            && let Some((left, right)) = operation.split_once("->")
            && let Ok(first) = left.parse::<i64>()
            && let Ok(second) = right.parse::<i64>() {
            instructions.push(Instruction {
                operation: Operation::Replace,
                first: Some(first),
                second: Some(second),
            });
        } else if operation.starts_with('/')
            && let Ok(first) = operation.trim_start_matches('/').parse::<i64>() {
            instructions.push(Instruction {
                operation: Operation::Divide,
                first: Some(first),
                second: None,
            });
        } else if operation.starts_with('*')
            && let Ok(first) = operation.trim_start_matches('*').parse::<i64>() {
            instructions.push(Instruction {
                operation: Operation::Multiply,
                first: Some(first),
                second: None,
            });
        } else if operation == "oct" {
            instructions.push(Instruction {
                operation: Operation::Octal,
                first: None,
                second: None,
            });
        } else if operation == "bksp" {
            instructions.push(Instruction {
                operation: Operation::Backspace,
                first: None,
                second: None,
            });
        } else if let Ok(first) = operation.trim_start_matches('*').parse::<i64>() {
            instructions.push(Instruction {
                operation: Operation::Append,
                first: Some(first),
                second: None,
            });
        } else {
            unreachable!("should never reach here");
        }
    }
    instructions
}

fn solve_part_1(input: &[Instruction]) -> i64 {
    let mut unique_numbers: HashSet<i64> = HashSet::new();
    press_buttons_rec(input, 0, 0, &mut unique_numbers);
    unique_numbers.iter().sum::<i64>()
}

fn solve_part_2(input: &[Instruction]) -> i64 {
    let mut queue: VecDeque<i64> = VecDeque::new();
    let mut visited: HashSet<i64> = HashSet::new();

    queue.push_back(0);
    visited.insert(0);

    while let Some(display_value) = queue.pop_front() {
        for instruction in input {
            let result = process_instruction(instruction, display_value);
            if result < 10_000 && !visited.contains(&result) {
                visited.insert(result);
                queue.push_back(result);
            }
        }
    }

    visited.iter().sum::<i64>()
}

fn press_buttons_rec(instructions: &[Instruction], display: i64, depth: i64, unique_numbers: &mut HashSet<i64>) {
    if depth == 3 {
        unique_numbers.insert(display);
        return;
    }

    for instruction in instructions {
        let result = process_instruction(instruction, display);
        press_buttons_rec(instructions, result, depth + 1, unique_numbers);
    }
}

fn process_instruction(instruction: &Instruction, display: i64) -> i64 {
    trace!("Executing instruction: {instruction:?}");
    match instruction.operation {
        Operation::Append => {
            if let Some(first) = instruction.first {
                trace!("Appending {first} to {display}");
                return display * 10 + first;
            }
        },
        Operation::Multiply => {
            if let Some(first) = instruction.first {
                trace!("Multiplying {display} by {first} -> {}", display * first);
                return display * first;
            }
        },
        Operation::Divide => {
            if let Some(first) = instruction.first {
                trace!("Dividing {display} by {first} -> {}", display / first);
                return display / first;
            }
        },
        Operation::Replace => {
            if let Some(first) = instruction.first && let Some(second) = instruction.second {
                trace!("Replacing {first} with {second} in {display}");
                let mut power = 1;
                let mut output = 0;
                let mut result = display;
                loop {
                    let quotient = result / 10;
                    let remainder = result % 10;
                    trace!("{result} / 10 = {quotient} r {remainder}");
                    if remainder == first {
                        output += second * power;
                    } else {
                        output += remainder * power;
                    }
                    result /= 10;
                    power *= 10;
                    if power > display {
                        break;
                    }
                }
                return output;
            }
        },
        Operation::Octal => {
            trace!("Converting {display} to octal");
            let mut power = 1;
            let mut output = 0;
            let mut result = display;
            while result > 0 {
                let quotient = result / 8;
                let remainder = result % 8;
                trace!("{result} / 8 = {quotient} r {remainder}");
                result /= 8;
                output += remainder * power;
                power *= 10;
            }
            return output;
        },
        Operation::Backspace => {
            trace!("Removing the last digit from {display}");
            return display / 10;
        },
    }
    unreachable!("should never reach here");
}

#[derive(Clone, Debug)]
struct Instruction {
    operation: Operation,
    first: Option<i64>,
    second: Option<i64>,
}

#[derive(Clone, Debug)]
enum Operation {
    Append,
    Multiply,
    Divide,
    Replace,
    Octal,
    Backspace,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_process_instruction() {
        let data: [(Instruction, i64, i64); 12] = [
            (Instruction { operation: Operation::Append, first: Some(3), second: None }, 0, 3),
            (Instruction { operation: Operation::Append, first: Some(3), second: None }, 3, 33),
            (Instruction { operation: Operation::Multiply, first: Some(11), second: None }, 0, 0),
            (Instruction { operation: Operation::Multiply, first: Some(11), second: None }, 123, 1353),
            (Instruction { operation: Operation::Divide, first: Some(7), second: None }, 118, 16),
            (Instruction { operation: Operation::Divide, first: Some(7), second: None }, 16, 2),
            (Instruction { operation: Operation::Replace, first: Some(1), second: Some(8) }, 101, 808),
            (Instruction { operation: Operation::Replace, first: Some(0), second: Some(8) }, 0, 8),
            (Instruction { operation: Operation::Replace, first: Some(1), second: Some(9) }, 81, 89),
            (Instruction { operation: Operation::Octal, first: None, second: None }, 123, 173),
            (Instruction { operation: Operation::Backspace, first: None, second: None }, 26, 2),
            (Instruction { operation: Operation::Backspace, first: None, second: None }, 2, 0),
        ];

        for (instruction, display, expected) in data {
            assert_eq!(process_instruction(&instruction, display), expected);
        }
    }

    #[test]
    fn test_part_1() {
        let data: [(&str, i64); 1] = [
            ("[9] [*9] [/2] [1->9] [oct] [bksp]", 4268),
        ];

        for (input, expected) in data {
            let input = parse_input(input);
            assert_eq!(solve_part_1(&input), expected);
        }
    }

    #[test]
    fn test_part_2() {
        let data: [(&str, i64); 1] = [
            ("[9] [*9] [/2] [1->9] [oct] [bksp]", 35_332_647),
        ];

        for (input, expected) in data {
            let input = parse_input(input);
            assert_eq!(solve_part_2(&input), expected);
        }
    }
}
