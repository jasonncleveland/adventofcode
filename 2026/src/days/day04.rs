use std::collections::HashSet;
use std::time::Instant;

use aoc_helpers::io::parse_string_list;
use log::debug;

pub fn solve(file_contents: &str) -> (String, String) {
    let parse_timer = Instant::now();
    let input = parse_string_list(file_contents);
    debug!("File parse: ({:?})", parse_timer.elapsed());

    let part1_timer = Instant::now();
    let part1 = solve_part_1(&input);
    debug!("Part 1: {} ({:?})", part1, part1_timer.elapsed());

    let part2_timer = Instant::now();
    let part2 = solve_part_2(&input);
    debug!("Part 2: {} ({:?})", part2, part2_timer.elapsed());

    (part1.to_string(), part2.to_string())
}

fn solve_part_1(input: &[&str]) -> usize {
    let mut total = 0;

    for barcode in input {
        total += calculate_minimum_pattern_length(barcode);
    }

    total
}

fn solve_part_2(input: &[&str]) -> usize {
    let line = input.join("");
    calculate_minimum_pattern_length(&line)
}

fn calculate_minimum_pattern_length(barcode: &str) -> usize {
    let chars = barcode.chars().collect::<Vec<char>>();
    for bucket_size in 1..=barcode.len() {
        let chunks = chars.chunks(bucket_size).collect::<Vec<&[char]>>();
        let mut is_valid = true;
        for index in 0..bucket_size {
            let mut unique_characters: HashSet<char> = HashSet::new();
            for chunk in &chunks {
                if let Some(&c) = chunk.get(index) && c != '?' {
                    unique_characters.insert(c);
                }
            }

            // If there is more than 1 unique character found per index, '?' excluded, the bucket size is invalid
            if unique_characters.len() > 1 {
                is_valid = false;
                break;
            }
        }

        if is_valid {
            return bucket_size;
        }
    }

    unreachable!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let data: [(&str, usize); 6] = [
            ("rgbrgbrgbr", 3),
            ("?rv", 2),
            ("o??v???y", 5),
            ("??bg?v??", 4),
            ("??b?????", 1),
            ("???", 1)
        ];

        for (input, expected) in data {
            let input = parse_string_list(input);
            assert_eq!(solve_part_1(&input), expected);
        }
    }

    #[test]
    fn test_part_2() {
        let data: [(&str, usize); 1] = [
            ("rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r", 16)
        ];

        for (input, expected) in data {
            let input = parse_string_list(input);
            assert_eq!(solve_part_2(&input), expected);
        }
    }
}
