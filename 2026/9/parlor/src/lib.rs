// Direction bits: which way a shape connects.
pub const UP: u8 = 0b0001;
pub const RIGHT: u8 = 0b0010;
pub const DOWN: u8 = 0b0100;
pub const LEFT: u8 = 0b1000;

/// (char, direction bits, base print time). Index `i` is bit `i` of a shape mask.
pub const SHAPES: [(char, u8, u64); 6] = [
    ('|', UP | DOWN, 2),
    ('-', LEFT | RIGHT, 3),
    ('F', DOWN | RIGHT, 5),
    ('7', DOWN | LEFT, 7),
    ('L', UP | RIGHT, 11),
    ('J', UP | LEFT, 13),
];

/// Shape mask: every shape still possible (a damaged `.` tile).
pub const ALL: u8 = 0b11_1111;
/// Shape mask: no trace possible (an obstruction `#`).
pub const NONE: u8 = 0;

/// Shape mask of every shape that connects in direction `dir`.
pub const fn shapes_with(dir: u8) -> u8 {
    let mut mask = 0;
    let mut i = 0;
    while i < SHAPES.len() {
        if SHAPES[i].1 & dir != 0 {
            mask |= 1 << i;
        }
        i += 1;
    }
    mask
}

/// Directions with their (row, col) offset and the opposite direction.
const NEIGHBOURS: [(u8, isize, isize, u8); 4] = [
    (UP, -1, 0, DOWN),
    (RIGHT, 0, 1, LEFT),
    (DOWN, 1, 0, UP),
    (LEFT, 0, -1, RIGHT),
];

/// (must, may): directions every candidate connects, and directions at
/// least one candidate connects. An empty mask gives (0, 0).
fn dirs(mask: u8) -> (u8, u8) {
    if mask == NONE {
        return (0, 0);
    }
    let mut must = 0b1111;
    let mut may = 0;
    for (i, &(_, d, _)) in SHAPES.iter().enumerate() {
        if mask & (1 << i) != 0 {
            must &= d;
            may |= d;
        }
    }
    (must, may)
}

/// Narrow every cell against its neighbours until nothing changes.
fn propagate(grid: &mut [Vec<u8>]) {
    let rows = grid.len();
    let cols = grid.first().map_or(0, |r| r.len());

    // standard fixed point algorithm
    let mut changed = true;
    while changed {
        changed = false;
        for r in 0..rows {
            for c in 0..cols {
                let mut mask = grid[r][c];

                // obstructions have nothing to narrow
                if mask == NONE {
                    continue;
                }

                for &(dir, dr, dc, back) in &NEIGHBOURS {
                    let nr = r as isize + dr;
                    let nc = c as isize + dc;
                    // off the board counts as an obstruction
                    let neighbour =
                        if nr < 0 || nc < 0 || nr as usize >= rows || nc as usize >= cols {
                            NONE
                        } else {
                            grid[nr as usize][nc as usize]
                        };

                    let (must, may) = dirs(neighbour);
                    if may & back == 0 {
                        // neighbour can't connect back: drop shapes pointing at it
                        mask &= !shapes_with(dir);
                    } else if must & back != 0 {
                        // neighbour must connect back: keep only shapes pointing at it
                        mask &= shapes_with(dir);
                    }
                }

                // a trace cell with no shapes left means a bug or a bad grid
                debug_assert!(mask != NONE, "no shape fits at ({r}, {c})");

                // write back and flag another pass if anything narrowed
                if mask != grid[r][c] {
                    grid[r][c] = mask;
                    changed = true;
                }
            }
        }
    }
}

/// Sum of base * position factor over every cell with exactly one shape left.
fn score(grid: &[Vec<u8>]) -> u64 {
    let mut total = 0;
    for (r, row) in grid.iter().enumerate() {
        for (c, &mask) in row.iter().enumerate() {
            if mask.count_ones() == 1 {
                let base = SHAPES[mask.trailing_zeros() as usize].2;
                total += base * (1 + r as u64 + 1000 * c as u64);
            }
        }
    }
    total
}

pub fn solve_part1(input: &str) -> u64 {
    let mut grid = parse(input);
    propagate(&mut grid);
    score(&grid)
}

pub fn solve_part2(_input: &str) -> u64 {
    todo!()
}

/// One row per line, one shape mask per tile.
fn parse(input: &str) -> Vec<Vec<u8>> {
    input
        .lines()
        .map(|l| l.chars().map(tile_mask).collect())
        .collect()
}

/// Shape mask for a single input tile.
fn tile_mask(c: char) -> u8 {
    match c {
        '.' => ALL,
        '#' => NONE,
        _ => {
            let i = SHAPES
                .iter()
                .position(|&(s, _, _)| s == c)
                .unwrap_or_else(|| panic!("unknown tile {c:?}"));
            1 << i
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART_1_EXAMPLES: &[(&str, &str, u64)] = &[
        (
            "given small",
            include_str!("../examples/p1_given_small.txt"),
            290521,
        ),
        ("tiny", include_str!("../examples/p1_tiny.txt"), 50104),
        (
            "given large",
            include_str!("../examples/p1_given_large.txt"),
            1853455,
        ),
    ];

    #[test]
    fn part1_examples() {
        for &(name, input, expected) in PART_1_EXAMPLES {
            assert_eq!(solve_part1(input.trim()), expected, "example: {name}");
        }
    }
}
