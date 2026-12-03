use std::collections::HashMap;
use std::time::Instant;

use log::debug;
use aoc_helpers::io::parse_char_grid;
use aoc_helpers::point2d::Point2d;

pub fn solve(file_contents: &str) -> (String, String) {
    let parse_timer = Instant::now();
    let input = parse_char_grid(file_contents);
    debug!("File parse: ({:?})", parse_timer.elapsed());

    let part1_timer = Instant::now();
    let part1 = solve_part_1(&input);
    debug!("Part 1: {} ({:?})", part1, part1_timer.elapsed());

    let part2_timer = Instant::now();
    let part2 = solve_part_2(&input);
    debug!("Part 2: {} ({:?})", part2, part2_timer.elapsed());

    (part1.to_string(), part2.to_string())
}

fn solve_part_1(input: &HashMap<Point2d, char>) -> i64 {
    let mut total = 0;

    let length = input.len().isqrt() as i64;

    for (location, value) in input {
        if *value == '#' {
            for i in 1..length {
                if input.get(&Point2d::new(location.x, location.y)) == Some(&'#')
                    && input.get(&Point2d::new(location.x + i, location.y)) == Some(&'#')
                    && input.get(&Point2d::new(location.x, location.y + i)) == Some(&'#')
                    && input.get(&Point2d::new(location.x + i, location.y + i)) == Some(&'#')
                {
                    total += 1;
                }
            }
        }
    }

    total
}

fn solve_part_2(input: &HashMap<Point2d, char>) -> i64 {
    let mut total = 0;

    let length = input.len().isqrt() as i64;
    for (location, value) in input {
        if *value == '#' {
            for i in 1..length {
                for x in 1..=i {
                    let y = i - x;
                    let north = Point2d::new(location.x, location.y);
                    let east = Point2d::new(north.x + x, north.y + y);
                    let south = Point2d::new(east.x - y, east.y + x);
                    let west = Point2d::new(south.x - x, south.y - y);

                    if input.get(&north) == Some(&'#')
                        && input.get(&east) == Some(&'#')
                        && input.get(&south) == Some(&'#')
                        && input.get(&west) == Some(&'#')
                    {
                        total += 1;
                    }
                }
            }
        }
    }

    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let data: [(&str, i64); 10] = [
            ("#...#
.....
.....
.....
#...#", 1),
            (".#..#
.....
.....
.#..#
.....", 1),
            (".....
.....
.##..
.##..
.....", 1),
            ("#.###
.##.#
##.##
.#.#.
.##.#", 1),
            ("#..#
.##.
.##.
#..#", 2),
            ("#...#
.....
..#.#
.....
#.#.#", 2),
            ("#...#..
.......
..#...#
.......
#...#..
.......
..#...#", 2),
            (".##..
.##.#
.....
#.##.
..##.", 2),
            ("#.#.#
.....
#.#.#
.....
#.#.#", 5),
            ("#####
#####
#####
#####
#####", 30)
        ];

        for (input, expected) in data {
            println!("{}", input);
            let input = parse_char_grid(input);
            assert_eq!(solve_part_1(&input), expected);
        }
    }

    #[test]
    fn test_part_2() {
        let data: [(&str, i64); 8] = [
            ("#...#
.....
.....
.....
#...#", 1),
            (".#...
....#
.....
#....
...#.", 1),
            ("..#..
.....
#...#
.....
..#..", 1),
            ("....#..
.......
#......
.......
......#
.......
..#....", 1),
            ("#..#..#
.......
.......
#..#..#
.......
.......
#..#..#", 6),
            ("..#....
....#..
.#....#
...#...
#....#.
..#....
....#..", 6),
            ("#.###
.##.#
##.##
.#.#.
.##.#", 5),
            ("#######
#######
#######
#######
#######
#######
#######", 196),
        ];

        for (input, expected) in data {
            let input = parse_char_grid(input);
            assert_eq!(solve_part_2(&input), expected);
        }
    }
}
