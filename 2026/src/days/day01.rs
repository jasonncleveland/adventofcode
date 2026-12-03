use std::collections::HashMap;
use std::time::Instant;

use aoc_helpers::io::parse_int_list;
use log::debug;

pub fn solve(file_contents: &str) -> (String, String) {
    let parse_timer = Instant::now();
    let input = parse_int_list(file_contents, '\n');
    debug!("File parse: ({:?})", parse_timer.elapsed());

    let part1_timer = Instant::now();
    let part1 = solve_part_1(&input);
    debug!("Part 1: {} ({:?})", part1, part1_timer.elapsed());

    let part2_timer = Instant::now();
    let part2 = solve_part_2(&input);
    debug!("Part 2: {} ({:?})", part2, part2_timer.elapsed());

    (part1.to_string(), part2.to_string())
}

fn solve_part_1(input: &[i64]) -> i64 {
    let mut frequency: HashMap<i64, i64> = HashMap::new();
    for &item in input {
        frequency.entry(item).and_modify(|e| *e += 1).or_insert(1);
    }

    let mut occurences: Vec<(i64, i64)> = frequency.iter().map(|(&k, &v)| (v, k)).collect();
    // Sort reverse to have the 3 most frequent
    occurences.sort_by(|a, b| b.cmp(a));

    occurences.iter().take(3).map(|(_v, k)| k).product()
}

fn solve_part_2(input: &[i64]) -> i64 {
    let mut frequency: HashMap<i64, i64> = HashMap::new();
    for &item in input {
        frequency.entry(item).and_modify(|e| *e += 1).or_insert(1);
    }

    let mut occurences: Vec<(i64, i64)> = frequency.iter().map(|(&k, &v)| (v, k)).collect();
    // Sort to have the 3 least frequent
    occurences.sort();

    occurences.iter().take(3).map(|(_v, k)| k).product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let data: [(&str, i64); 1] = [(
            "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76",
            186_276,
        )];

        for (input, expected) in data {
            let input = parse_int_list(input, '\n');
            assert_eq!(solve_part_1(&input), expected);
        }
    }

    #[test]
    fn test_part_2() {
        let data: [(&str, i64); 1] = [(
            "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76",
            193_050,
        )];

        for (input, expected) in data {
            let input = parse_int_list(input, '\n');
            assert_eq!(solve_part_2(&input), expected);
        }
    }
}
