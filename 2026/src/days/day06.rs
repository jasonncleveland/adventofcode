use std::collections::{HashMap, HashSet};
use std::time::Instant;

use aoc_helpers::graph::{Edge, Node};
use aoc_helpers::matrix::{flip_in_place, rotate_in_place};
use aoc_helpers::point2d::Point2d;
use log::debug;

pub fn solve(file_contents: &str) -> (String, String) {
    let parse_timer = Instant::now();
    let input = parse_input(file_contents);
    debug!("File parse: ({:?})", parse_timer.elapsed());

    let part1_timer = Instant::now();
    let part1 = solve_part_1(&input);
    debug!("Part 1: {} ({:?})", part1, part1_timer.elapsed());

    let part2_timer = Instant::now();
    let part2 = solve_part_2(&input, Point2d::new(47, 30), Point2d::new(29, 59), Point2d::new(56, 35), 2026);
    // let part2 = solve_part_2(&input, Point2d::new(11, 20), Point2d::new(10, 22), Point2d::new(12, 20), 7);
    debug!("Part 2: {} ({:?})", part2, part2_timer.elapsed());

    (part1.to_string(), part2)
}

fn parse_input(file_contents: &str) -> HashMap<i64, Node<i64, i64>> {
    let mut graph: HashMap<i64, Node<i64, i64>> = HashMap::new();
    for line in file_contents.lines() {
        if let Some((left, right)) = line.split_once('-') && let Ok(origin) = left.parse::<i64>() {
            let edges = right
                .split(',')
                .flat_map(str::parse::<i64>)
                .map(|v| Edge::new(v, 1))
                .collect::<Vec<Edge<i64>>>();

            // Insert edges from current node
            if let Some(node) = graph.get_mut(&origin) {
                for edge in &edges {
                    if !node.edges.contains(edge) {
                        node.edges.push(*edge);
                    }
                }
            } else {
                graph.insert(origin, Node::new(origin, edges.clone()));
            }

            // Append connection to current node to all edge nodes
            let origin_edge = Edge::new(origin, 1);
            for edge in &edges {
                if let Some(node) = graph.get_mut(&edge.value) {
                    if !node.edges.contains(&origin_edge) {
                        node.edges.push(origin_edge);
                    }
                } else {
                    graph.insert(edge.value, Node::new(edge.value, Vec::from([origin_edge])));
                }
            }
        }
    }

    graph
}

fn solve_part_1(input: &HashMap<i64, Node<i64, i64>>) -> i64 {
    let mut graph_copy = input.clone();
    let mut node_ids_to_remove: HashSet<i64> = HashSet::new();
    loop {
        // Find any nodes that have less than 4 connections
        for node in graph_copy.values() {
            if node.edges.len() < 4 {
                node_ids_to_remove.insert(node.id);
            }
        }

        // Remove nodes
        for node_id in &node_ids_to_remove {
            graph_copy.remove(node_id);
        }

        // Remove edges
        for node in graph_copy.values_mut() {
            for node_id_to_remove in &node_ids_to_remove {
                if let Some(removed_edge_index) = node.edges.iter().position(|e| e.value == *node_id_to_remove) {
                    node.edges.remove(removed_edge_index);
                }
            }
        }

        // Reset working list
        node_ids_to_remove.clear();

        if graph_copy.len() == 1 {
            break;
        }
    }

    if let Some(&node_id) = graph_copy.keys().next() {
        return node_id;
    }
    unreachable!();
}

fn solve_part_2(input: &HashMap<i64, Node<i64, i64>>, a: Point2d, b: Point2d, c: Point2d, d: i64) -> String {
    // Build the grid
    let width = input.len().isqrt();
    let corners = input.values().filter(|v| v.edges.len() == 2).collect::<Vec<_>>();

    let mut grid: Vec<Vec<i64>> = vec![vec![0; width]; width];
    let mut visited: HashSet<i64> = HashSet::new();

    // Pick an arbitrary corner to start from as the top left
    if let Some(node) = corners.first() {
        // Put the found node in the to left corner
        visited.insert(node.id);
        grid[0][0] = node.id;

        // Fill the top row
        // Pick an arbitrary edge to be the start of the top row
        let top = node.edges[0];
        let mut current_column = 1;
        if let Some(mut current_node) = input.get(&top.value) {
            visited.insert(current_node.id);
            grid[0][current_column] = current_node.id;
            current_column += 1;

            'nodes: loop {
                'edges: for edge in &current_node.edges {
                    if let Some(next_node) = input.get(&edge.value) && !visited.contains(&next_node.id) {
                        if next_node.edges.len() == 3 {
                            // Three edges means a side piece. Insert then continue
                            visited.insert(next_node.id);
                            grid[0][current_column] = next_node.id;
                            current_node = next_node;
                            current_column += 1;
                            break 'edges;
                        } else if next_node.edges.len() == 2 {
                            // Two edge means a corner piece. Insert then stop
                            visited.insert(next_node.id);
                            grid[0][current_column] = next_node.id;
                            break 'nodes;
                        }
                    }
                }
            }
        }

        // Fill out the left column
        // Pick an arbitrary edge to be the start of the left column
        let left = node.edges[1];
        let mut current_row = 1;
        if let Some(mut current_node) = input.get(&left.value) {
            visited.insert(current_node.id);
            grid[current_row][0] = current_node.id;
            current_row += 1;

            'nodes: loop {
                'edges: for edge in &current_node.edges {
                    if let Some(next_node) = input.get(&edge.value) && !visited.contains(&next_node.id) {
                        if next_node.edges.len() == 3 {
                            // Three edges means a side piece. Insert then continue
                            visited.insert(next_node.id);
                            grid[current_row][0] = next_node.id;
                            current_node = next_node;
                            current_row += 1;
                            break 'edges;
                        } else if next_node.edges.len() == 2 {
                            // Two edge means a corner piece. Insert then stop
                            visited.insert(next_node.id);
                            grid[current_row][0] = next_node.id;
                            break 'nodes;
                        }
                    }
                }
            }
        }

        // Fill out the rest of the grid
        for row in 1..width {
            for column in 1..width {
                // Get the nodes above and to the left
                let top_node_edge = Edge { value: grid[row - 1][column], weight: 1 };
                let left_node_edge = Edge { value: grid[row][column - 1], weight: 1 };
                // Search for the single unvisited node that has connections to both neighbouring nodes
                if let Some(next_node) = input.values().find(
                    |v| !visited.contains(&v.id) && v.edges.contains(&top_node_edge) && v.edges.contains(&left_node_edge)
                ) {
                    visited.insert(next_node.id);
                    grid[row][column] = next_node.id;
                }
            }
        }
    }

    // Search for the correct orientation by rotating and flipping the given square
    // There are 8 possible orientations the square could be in, rotated 90 degrees 4 times and each rotation flipped
    for _ in 0..4 {
        // Try grid as given
        if let Some(result) = check_positions(&grid, a, b, c, d) {
            return format!("{},{}", result.x, result.y);
        }

        // Flip horizontally
        flip_in_place(&mut grid);
        if let Some(result) = check_positions(&grid, a, b, c, d) {
            return format!("{},{}", result.x, result.y);
        }

        // Flip back for next rotation
        // Memory allocation is so expensive that it's faster to rotate in place twice vs allocating
        flip_in_place(&mut grid);

        // Rotate 90 degrees right for next iteration
        rotate_in_place(&mut grid);
    }

    unreachable!();
}

fn check_positions(grid: &[Vec<i64>], a: Point2d, b: Point2d, c: Point2d, d: i64) -> Option<Point2d> {
    let mut a_position = Point2d::new(0, 0);
    let mut b_position = Point2d::new(0, 0);
    let mut c_position = Point2d::new(0, 0);
    let mut d_position = Point2d::new(0, 0);

    for (row, r) in grid.iter().enumerate() {
        for (column, c) in r.iter().enumerate() {
            if *c == 1 {
                a_position = Point2d::new(row as i64, column as i64);
            }
            if *c == 2 {
                b_position = Point2d::new(row as i64, column as i64);
            }
            if *c == 3 {
                c_position = Point2d::new(row as i64, column as i64);
            }
            if *c == d {
                d_position = Point2d::new(row as i64, column as i64);
            }
        }
    }

    // Calculate the delta between the expected and found position of 1
    // Apply the delta to the positions of 2 and 3.
    // If the positions match, return the found position of the target value plus the delta
    let delta = Point2d::new(a.x - a_position.x, a.y - a_position.y);
    let a_offset = Point2d::new(a_position.x + delta.x, a_position.y + delta.y);
    let b_offset = Point2d::new(b_position.x + delta.x, b_position.y + delta.y);
    let c_offset = Point2d::new(c_position.x + delta.x, c_position.y + delta.y);
    let d_offset = Point2d::new(d_position.x + delta.x, d_position.y + delta.y);
    if a_offset == a && b_offset == b && c_offset == c {
        return Some(d_offset);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1() {
        let data: [(&str, i64); 1] = [
            ("7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3", 6),
        ];

        for (input, expected) in data {
            let input = parse_input(input);
            assert_eq!(solve_part_1(&input), expected);
        }
    }

    #[test]
    fn test_part_2() {
        let data: [(&str, &str); 1] = [
            ("7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3", "12,22"),
        ];

        for (input, expected) in data {
            let input = parse_input(input);
            assert_eq!(solve_part_2(&input, Point2d::new(11, 20), Point2d::new(10, 22), Point2d::new(12, 20), 7), expected);
        }
    }
}
