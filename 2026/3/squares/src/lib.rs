use std::collections::HashSet;

type Grid = Vec<Vec<bool>>;

fn parse(input: &str) -> Grid {
    input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect()
}

fn is_square(grid: &Grid, r: usize, c: usize, s: usize) -> bool {
    let top_left = grid[r][c];
    let top_right = grid[r][c + s];
    let bottom_left = grid[r + s][c];
    let bottom_right = grid[r + s][c + s];

    [top_left, top_right, bottom_left, bottom_right]
        .iter()
        .all(|x| *x)
}

pub fn run_part_1(input: &str) -> u64 {
    let grid = parse(input);
    let rows = grid.len();
    let cols = grid.first().map_or(0, Vec::len);

    let mut count = 0;
    for r in 0..rows {
        for c in 0..cols {
            let max_side = (rows - 1 - r).min(cols - 1 - c);
            for s in 1..=max_side {
                if is_square(&grid, r, c, s) {
                    count += 1;
                }
            }
        }
    }
    count
}

type Point = (i64, i64);

fn parse_trees(input: &str) -> HashSet<Point> {
    input
        .lines()
        .enumerate()
        .flat_map(|(r, line)| {
            line.chars()
                .enumerate()
                .filter(|&(_, ch)| ch == '#')
                .map(move |(c, _)| (r as i64, c as i64))
        })
        .collect()
}

/// Given one side of a square from `p` to `q`, return the other two corners:
/// the side rotated 90°, starting from `p` and from `q`.
fn other_corners(p: Point, q: Point) -> (Point, Point) {
    let (dr, dc) = (q.0 - p.0, q.1 - p.1);
    let (rr, rc) = (-dc, dr);
    ((p.0 + rr, p.1 + rc), (q.0 + rr, q.1 + rc))
}

pub fn run_part_2(input: &str) -> u64 {
    let trees = parse_trees(input);

    let mut count = 0;
    for &p in &trees {
        for &q in &trees {
            if p == q {
                continue;
            }
            let (a, b) = other_corners(p, q);
            if trees.contains(&a) && trees.contains(&b) {
                count += 1;
            }
        }
    }
    // each square is found once from each of its four sides
    count / 4
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART_1_EXAMPLES: &[(&str, &str, u64)] = &[
        (
            "outer corners",
            include_str!("../examples/p1_outer_corners.txt"),
            1,
        ),
        (
            "offset square",
            include_str!("../examples/p1_offset_square.txt"),
            1,
        ),
        (
            "adjacent block",
            include_str!("../examples/p1_adjacent_block.txt"),
            1,
        ),
        (
            "noisy grid",
            include_str!("../examples/p1_noisy_grid.txt"),
            1,
        ),
        (
            "nested squares",
            include_str!("../examples/p1_nested_squares.txt"),
            2,
        ),
        (
            "shared corner",
            include_str!("../examples/p1_shared_corner.txt"),
            2,
        ),
        (
            "two disjoint squares",
            include_str!("../examples/p1_two_disjoint_squares.txt"),
            2,
        ),
        (
            "two blocks",
            include_str!("../examples/p1_two_blocks.txt"),
            2,
        ),
        (
            "four small one large",
            include_str!("../examples/p1_four_small_one_large.txt"),
            5,
        ),
        (
            "full grid",
            include_str!("../examples/p1_full_grid.txt"),
            30,
        ),
    ];

    #[test]
    fn part1() {
        for &(name, input, expected) in PART_1_EXAMPLES {
            assert_eq!(run_part_1(input.trim()), expected, "example: {name}");
        }
    }

    const PART_2_EXAMPLES: &[(&str, &str, u64)] = &[
        (
            "axis aligned",
            include_str!("../examples/p2_axis_aligned.txt"),
            1,
        ),
        ("tilted", include_str!("../examples/p2_tilted.txt"), 1),
        ("diamond", include_str!("../examples/p2_diamond.txt"), 1),
        (
            "tilted wide",
            include_str!("../examples/p2_tilted_wide.txt"),
            1,
        ),
        ("lattice", include_str!("../examples/p2_lattice.txt"), 6),
        (
            "tilted lattice",
            include_str!("../examples/p2_tilted_lattice.txt"),
            6,
        ),
        (
            "noisy grid",
            include_str!("../examples/p2_noisy_grid.txt"),
            5,
        ),
        (
            "full grid",
            include_str!("../examples/p2_full_grid.txt"),
            196,
        ),
    ];

    #[test]
    fn part2() {
        for &(name, input, expected) in PART_2_EXAMPLES {
            assert_eq!(run_part_2(input.trim()), expected, "example: {name}");
        }
    }
}
