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

fn parse_input(file_contents: &str) -> Vec<Button> {
    let mut instructions: Vec<Button> = Vec::new();
    for operation in file_contents.trim_start_matches('[').trim_end_matches(']').split("] [") {
        if operation.contains("->")
            && let Some((left, right)) = operation.split_once("->")
            && let Ok(old) = left.parse::<i64>()
            && let Ok(new) = right.parse::<i64>() {
            instructions.push(Button::Replace(old, new));
        } else if operation.starts_with('/')
            && let Ok(value) = operation.trim_start_matches('/').parse::<i64>() {
            instructions.push(Button::Divide(value));
        } else if operation.starts_with('*')
            && let Ok(value) = operation.trim_start_matches('*').parse::<i64>() {
            instructions.push(Button::Multiply(value));
        } else if operation == "oct" {
            instructions.push(Button::Octal);
        } else if operation == "bksp" {
            instructions.push(Button::Backspace);
        } else if let Ok(value) = operation.parse::<i64>() {
            instructions.push(Button::Append(value));
        } else {
            unreachable!("should never reach here");
        }
    }
    instructions
}

fn solve_part_1(input: &[Button]) -> i64 {
    let mut unique_numbers: HashSet<i64> = HashSet::new();
    press_buttons_rec(input, 0, 0, &mut unique_numbers);
    unique_numbers.iter().sum::<i64>()
}

fn solve_part_2(input: &[Button]) -> i64 {
    let mut queue: VecDeque<i64> = VecDeque::new();
    let mut visited: HashSet<i64> = HashSet::new();

    queue.push_back(0);
    visited.insert(0);

    while let Some(display_value) = queue.pop_front() {
        for instruction in input {
            let result = press_button(instruction, display_value);
            if result < 10_000 && !visited.contains(&result) {
                visited.insert(result);
                queue.push_back(result);
            }
        }
    }

    visited.iter().sum::<i64>()
}

fn press_buttons_rec(instructions: &[Button], display: i64, depth: i64, unique_numbers: &mut HashSet<i64>) {
    if depth == 3 {
        unique_numbers.insert(display);
        return;
    }

    for instruction in instructions {
        let result = press_button(instruction, display);
        press_buttons_rec(instructions, result, depth + 1, unique_numbers);
    }
}

fn press_button(instruction: &Button, display: i64) -> i64 {
    trace!("Executing instruction: {instruction:?}");
    match instruction {
        Button::Append(value) => {
            trace!("Appending {value} to {display}");
            display * 10 + value
        },
        Button::Multiply(value) => {
            trace!("Multiplying {display} by {value} -> {}", display * value);
            display * value
        },
        Button::Divide(value) => {
            trace!("Dividing {display} by {value} -> {}", display / value);
            display / value
        },
        Button::Replace(old, new) => {
            trace!("Replacing {old} with {new} in {display}");
            let mut power = 1;
            let mut output = 0;
            let mut result = display;
            loop {
                let quotient = result / 10;
                let remainder = result % 10;
                trace!("{result} / 10 = {quotient} r {remainder}");
                if remainder == *old {
                    output += new * power;
                } else {
                    output += remainder * power;
                }
                result /= 10;
                power *= 10;
                if power > display {
                    break;
                }
            }
            output
        },
        Button::Octal => {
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
            output
        },
        Button::Backspace => {
            trace!("Removing the last digit from {display}");
            display / 10
        },
    }
}

#[derive(Debug)]
enum Button {
    Append(i64),
    Multiply(i64),
    Divide(i64),
    Replace(i64, i64),
    Octal,
    Backspace,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_press_button() {
        let data: [(Button, i64, i64); 12] = [
            (Button::Append(3), 0, 3),
            (Button::Append(3), 3, 33),
            (Button::Multiply(11), 0, 0),
            (Button::Multiply(11), 123, 1353),
            (Button::Divide(7), 118, 16),
            (Button::Divide(7), 16, 2),
            (Button::Replace(1, 8), 101, 808),
            (Button::Replace(0, 8), 0, 8),
            (Button::Replace(1, 9), 81, 89),
            (Button::Octal, 123, 173),
            (Button::Backspace, 26, 2),
            (Button::Backspace, 2, 0),
        ];

        for (instruction, display, expected) in data {
            assert_eq!(press_button(&instruction, display), expected);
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
