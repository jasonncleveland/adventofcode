use std::collections::HashMap;
use std::fs::read_to_string;
use std::io::Error;

use super::point2d::Point2d;
use super::range::Range;

/// # Panics
///
/// Will panic if the file does not exist
#[inline]
pub fn read_file(file_name: &str) -> Result<String, Error> {
    // Some input has a Byte Order Mark at the start of the input.
    // We need to remove the BOM before parsing
    // Strip trailing newline to help parsing
    let file_contents = read_to_string(file_name)?
        .trim_start_matches("\u{feff}")
        .trim_end_matches('\n')
        .to_string();
    Ok(file_contents)
}

/// # Panics
///
/// Will panic if input string is not an integer
#[inline]
#[must_use]
pub fn parse_int(file_contents: &str) -> i64 {
    file_contents
        .parse::<i64>()
        .expect("Input string is not a single number")
}

#[inline]
#[must_use]
pub fn parse_int_list(file_contents: &str, separator: char) -> Vec<i64> {
    let mut result: Vec<i64> = Vec::new();
    for line in file_contents.split(separator) {
        if let Ok(value) = line.parse::<i64>() {
            result.push(value);
        }
    }
    result
}

#[inline]
#[must_use]
pub fn parse_string_list(file_contents: &str) -> Vec<&str> {
    file_contents.lines().collect()
}

#[inline]
#[must_use]
pub fn parse_char_list(file_contents: &str) -> Vec<char> {
    file_contents.chars().collect()
}

#[inline]
#[must_use]
pub fn parse_range_list(file_contents: &str, separator: char) -> Vec<Range> {
    let mut result: Vec<Range> = Vec::new();
    for line in file_contents.split(separator) {
        if let Some((left, right)) = line.split_once('-')
            && let Ok(start) = left.parse::<i64>()
            && let Ok(end) = right.parse::<i64>()
        {
            result.push(Range::new(start, end));
        }
    }
    result
}

#[inline]
#[must_use]
pub fn parse_char_grid(file_contents: &str) -> HashMap<Point2d, char> {
    let mut result: HashMap<Point2d, char> = HashMap::new();
    for (y, line) in file_contents.lines().enumerate() {
        for (x, c) in line.chars().enumerate() {
            result.insert(Point2d::new(x as i64, y as i64), c);
        }
    }
    result
}

#[inline]
#[must_use]
pub fn parse_char_vec(file_contents: &str) -> Vec<Vec<char>> {
    file_contents
        .lines()
        .map(|line| line.chars().collect())
        .collect()
}
