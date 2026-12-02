use std::collections::HashMap;
use std::time::Instant;

use aoc_helpers::io::parse_char_list;
use log::debug;

pub fn solve(file_contents: &str) -> (String, String) {
    let parse_timer = Instant::now();
    let input = parse_char_list(file_contents);
    debug!("File parse: ({:?})", parse_timer.elapsed());

    let part1_timer = Instant::now();
    let part1 = solve_part_1(&input);
    debug!("Part 1: {} ({:?})", part1, part1_timer.elapsed());

    let part2_timer = Instant::now();
    let part2 = solve_part_2(&input);
    debug!("Part 2: {} ({:?})", part2, part2_timer.elapsed());

    (part1.to_string(), part2.to_string())
}

fn solve_part_1(input: &[char]) -> i64 {
    get_distance_travelled(input)
}

fn solve_part_2(input: &[char]) -> i64 {
    const ORDER: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o'];

    // Calculate the frequencies of each character
    let mut counts: HashMap<char, i64> = HashMap::new();
    for next_char in input {
        counts.entry(*next_char).and_modify(|v| *v += 1).or_insert(1);
    }

    // Generate a new ordering to maximize distance travelled
    let mut new_input: Vec<char> = Vec::with_capacity(input.len());
    for c in ORDER {
        let count = counts.entry(c).or_default();
        for _ in 0..*count {
            new_input.push(c);
        }
    }

    get_distance_travelled(&new_input)
}

fn get_distance_travelled(instructions: &[char]) -> i64 {
    const PATTERN: [char; 6] = ['r', 'o', 'y', 'g', 'b', 'v'];

    let mut total = 0;

    let mut current_position = 0;

    for next_char in instructions {
        let mut distance = 0;
        loop {
            distance += 1;
            current_position += 1;
            // Wrap around
            if current_position == PATTERN.len() {
                current_position = 0;
            }
            if PATTERN[current_position] == *next_char {
                break;
            }
        }
        total += distance;
    }

    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let data: [(&str, i64); 4] = [
            ("obbvb", 16),
            ("roygbv", 11),
            ("vbgyor", 30),
            ("vvvvvv", 35)
        ];

        for (input, expected) in data {
            let input = parse_char_list(input);
            assert_eq!(solve_part_1(&input), expected);
        }
    }

    #[test]
    fn test_part_2() {
        let data: [(&str, i64); 4] = [
            ("rybryb", 32),
            ("vrvbvg", 33),
            ("groovyyoyo", 55),
            ("roygbvroygbvroygbv", 103)
        ];

        for (input, expected) in data {
            let input = parse_char_list(input);
            assert_eq!(solve_part_2(&input), expected);
        }
    }
}
