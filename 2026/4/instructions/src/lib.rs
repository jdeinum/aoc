pub fn part1(input: &str) -> u64 {
    todo!()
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
