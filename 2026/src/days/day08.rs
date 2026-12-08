use std::time::Instant;

use log::debug;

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

fn parse_input(file_contents: &str) -> Parameters {
    let mut lines = file_contents.lines();
    if let Some(first_line) = lines.next()
        && let Some((_, seed)) = first_line.split_once(": ")
        && let Some(second_line) = lines.next()
        && let Some((_, start_str)) = second_line.split_once(": ")
        && let Ok(start_index) = start_str.parse::<usize>()
        && let Some(third_line) = lines.next()
        && let Some((_, length_str)) = third_line.split_once(": ")
        && let Ok(length) = length_str.parse::<usize>() {
        return Parameters {
            seed: seed.to_string(),
            start_index,
            length
        }
    }

    unreachable!();
}

fn solve_part_1(input: &Parameters) -> String {
    let start_index = input.start_index;
    let length = input.length;

    let password = generate_password(&input.seed, start_index + length);

    if let Some(completed_password) = password.get(start_index - 1..start_index - 1 + length) {
        return completed_password.iter().collect();
    }

    unreachable!();
}

fn solve_part_2(input: &Parameters) -> String {
    let start_index = input.start_index + 100_000_000_000_000;
    let length = input.length;

    // Find which iteration generates the final password
    let mut password_length = input.seed.len();
    let mut iteration = 0;
    while password_length < start_index + length {
        iteration += 1;
        password_length += iteration;
    }

    let final_block_start_index = password_length - iteration;
    let offset_start_index = start_index - final_block_start_index;

    // Build the necessary password size to contain the final block
    let password = generate_password(&input.seed, iteration * 2);

    // Calculate where the final password is located
    // The final block is the reverse so we need to start from the right side minus the offset
    let end_index = iteration * 2 - offset_start_index;
    let start_index = end_index - length;

    if let Some(completed_password) = password.get(start_index..end_index) {
        return completed_password.iter().rev().collect();
    }

    unreachable!();
}

fn generate_password(seed: &str, length: usize) -> Vec<char> {
    let mut password: Vec<char> = Vec::with_capacity(length);
    password.extend(seed.chars());

    let mut iteration = 1;
    while password.len() < length {
        // Bulk copy the range, then reverse the appended tail in place
        let from = iteration - 1;
        let to = iteration * 2 - 1;
        let start = password.len();
        password.extend_from_within(from..to);
        password[start..].reverse();

        iteration += 1;
    }
    password
}

#[derive(Clone, Debug)]
struct Parameters {
    seed: String,
    start_index: usize,
    length: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let data: [(&str, &str); 1] = [
            ("Seed: abcde
Password start: 60
Password length: 8
", "dceacbed"),
        ];

        for (input, expected) in data {
            let input = parse_input(input);
            assert_eq!(solve_part_1(&input), expected);
        }
    }

    #[test]
    fn test_part_2() {
        let data: [(&str, &str); 1] = [
            ("Seed: abcde
Password start: 60
Password length: 8
", "edebcaac"),
        ];

        for (input, expected) in data {
            let input = parse_input(input);
            assert_eq!(solve_part_2(&input), expected);
        }
    }
}
