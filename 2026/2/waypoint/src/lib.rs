use std::collections::HashMap;

const PATTERN: &str = "roygbv";

fn pos(c: char) -> usize {
    PATTERN.find(c).expect("char not in pattern")
}

fn distance(a: char, b: char) -> u64 {
    PATTERN
        .chars()
        .cycle()
        .skip(pos(a) + 1)
        .position(|c| c == b)
        .unwrap() as u64
        + 1
}

/// Distances for every (from, to) pair, so each one is computed once.
fn distance_map() -> HashMap<(char, char), u64> {
    PATTERN
        .chars()
        .flat_map(|a| PATTERN.chars().map(move |b| ((a, b), distance(a, b))))
        .collect()
}

pub fn run_part_1(input: &str) -> u64 {
    let distances = distance_map();
    input
        .chars()
        .fold(('r', 0), |(current, total), c| {
            (
                c,
                total
                    + distances
                        .get(&(current, c))
                        .ok_or(format!("no distance between {current} and {c}"))
                        .unwrap(),
            )
        })
        .1
}

pub fn run_part_2(input: &str) -> u64 {
    let distances = distance_map();
    input
        .chars()
        .fold(('r', 0), |(current, total), c| {
            (
                c,
                total
                    + distances
                        .get(&(current, c))
                        .ok_or(format!("no distance between {current} and {c}"))
                        .unwrap(),
            )
        })
        .1
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let input = "obbvb";
        assert_eq!(run_part_1(input), 16);
    }

    #[test]
    fn part2() {
        let input = "obbvb";
        assert_eq!(run_part_2(input), 32);
    }
}
