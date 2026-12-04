/// ASCII only so managing as bytes avoids character boundary issues
pub fn part1(input: &str) -> u64 {
    input.lines().map(|l| min_period(l.as_bytes()) as u64).sum()
}

/// Shortest instruction list that can reproduce `line`.
fn min_period(line: &[u8]) -> usize {
    (1..=line.len())
        .find(|&p| fits(line, p))
        .expect("some instruction list should be able to repeat this")
}

/// Can a pattern of length p reproduce line?
fn fits(line: &[u8], p: usize) -> bool {
    let mut pattern = vec![b'?'; p];
    line.iter().enumerate().all(|(i, &c)| {
        let slot = &mut pattern[i % p];

        // this position in line is ? or the pattern already contains the correct char
        if c == b'?' || *slot == c {
            true
        }
        // slot is still ? and the char in the line is not ? , set the character and continue
        else if *slot == b'?' {
            *slot = c;
            true
        }
        // a character that does not match
        else {
            false
        }
    })
}
pub fn part2(input: &str) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART_1_EXAMPLES: &[(&str, &str, u64)] = &[
        ("given", include_str!("../examples/p1_given.txt"), 16),
        (
            "full repeat",
            include_str!("../examples/p1_full_repeat.txt"),
            3,
        ),
        (
            "truncated repeat",
            include_str!("../examples/p1_truncated_repeat.txt"),
            3,
        ),
        ("no repeat", include_str!("../examples/p1_no_repeat.txt"), 6),
        (
            "single color",
            include_str!("../examples/p1_single_color.txt"),
            1,
        ),
        (
            "single char",
            include_str!("../examples/p1_single_char.txt"),
            1,
        ),
        (
            "all unknown",
            include_str!("../examples/p1_all_unknown.txt"),
            1,
        ),
        (
            "unknown shortens",
            include_str!("../examples/p1_unknown_shortens.txt"),
            2,
        ),
        (
            "unknown bridges",
            include_str!("../examples/p1_unknown_bridges.txt"),
            3,
        ),
        (
            "non divisor period",
            include_str!("../examples/p1_non_divisor_period.txt"),
            4,
        ),
        (
            "nearly periodic",
            include_str!("../examples/p1_nearly_periodic.txt"),
            8,
        ),
        (
            "alternating unknowns",
            include_str!("../examples/p1_alternating_unknowns.txt"),
            5,
        ),
        (
            "mixed lines",
            include_str!("../examples/p1_mixed_lines.txt"),
            18,
        ),
    ];

    #[test]
    fn part1_examples() {
        for &(name, input, expected) in PART_1_EXAMPLES {
            assert_eq!(part1(input.trim()), expected, "example: {name}");
        }
    }
}
