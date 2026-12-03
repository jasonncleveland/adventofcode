use std::collections::{HashMap, HashSet};
use std::time::Instant;

use aoc_helpers::io::parse_char_grid;
use aoc_helpers::point2d::Point2d;
use log::{debug, trace};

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

    let trees: HashSet<Point2d> = input.keys().filter(|x| input.get(x) == Some(&'#')).copied().collect();

    for north in &trees {
        trace!("Choosing {} as north square", north);
        for east in &trees {
            if north == east || east.x <= north.x || east.y < north.y {
                // Ignore the same tree and any that are to the left of the start point
                continue;
            }
            trace!("Choosing {} as east square", east);

            let dx = east.x - north.x;
            let dy = east.y - north.y;
            trace!("Delta: ({}, {})", dx, dy);
            let south = Point2d::new(east.x - dy, east.y + dx);
            trace!("Choosing {} as south square: {:?}", south, trees.contains(&south));
            if trees.contains(&south) {
                let west = Point2d::new(south.x - dx, south.y - dy);
                trace!("Choosing {} as west square: {:?}", west, trees.contains(&west));
                if trees.contains(&west) {
                    trace!("Found potential square with points {}, {}, {}, {}", north, east, south, west);
                    total += 1;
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
