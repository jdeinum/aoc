use std::collections::{HashMap, VecDeque};

/// I think this is a topological sort problem? I think DP also works here and has the benefit of
/// avoiding more work. I'll stick to topo sort.
pub fn solve_part1(input: &str) -> String {
    solve_topo(input, "SHOVEL")
}

/// I am guessing that X cannot be solved step by step, and required some form of Gaussian
/// elimination. I will use a crate to make this a bit simpler.
pub fn solve_part2(input: &str) -> String {
    solve_linear(input, "X")
}

/// Treats every instruction as a linear equation and solves them all at once:
///   at:      P          = (x, y)
///   offset:  Y - X      = (dx, dy)
///   between: 2Z - A - B = 0
///
/// The system is underdetermined, so we take the minimum norm least squares solution via SVD. Any
/// location that is actually pinned down by the equations has the same value in every solution.
pub fn solve_linear(input: &str, target: &str) -> String {
    use nalgebra::{DMatrix, SVD};

    let (ids, rows) = parse_lines(input);

    let mut a = DMatrix::<f64>::zeros(rows.len(), ids.len());
    let mut b = DMatrix::<f64>::zeros(rows.len(), 2);
    for (r, &(i, def)) in rows.iter().enumerate() {
        match def {
            Def::At(x, y) => {
                a[(r, i)] = 1.0;
                b[(r, 0)] = x as f64;
                b[(r, 1)] = y as f64;
            }
            Def::Offset(o, dx, dy) => {
                a[(r, i)] += 1.0;
                a[(r, o)] -= 1.0;
                b[(r, 0)] = dx as f64;
                b[(r, 1)] = dy as f64;
            }
            Def::Between(p, q) => {
                a[(r, i)] += 2.0;
                a[(r, p)] -= 1.0;
                a[(r, q)] -= 1.0;
            }
        }
    }

    let sol = SVD::new(a, true, true).solve(&b, 1e-9).unwrap();
    let t = ids[target];
    let (x, y) = (sol[(t, 0)], sol[(t, 1)]);
    format!("{},{}", x.round() as i64, y.round() as i64)
}

#[derive(Clone, Copy)]
enum Def {
    At(i64, i64),
    Offset(usize, i64, i64),
    Between(usize, usize),
}

/// "17,-161" -> (17, -161)
fn pair(s: &str) -> (i64, i64) {
    let (a, b) = s.split_once(',').unwrap();
    (a.parse().unwrap(), b.parse().unwrap())
}

/// Returns name -> index, plus every line as (defined name, definition), in input order.
/// A name gets an index the first time it appears anywhere, including on the right-hand side.
/// Names can be defined more than once, so there can be several entries for the same index.
fn parse_lines(input: &str) -> (HashMap<&str, usize>, Vec<(usize, Def)>) {
    let mut ids: HashMap<&str, usize> = HashMap::new();
    let mut id = |name| {
        let next = ids.len();
        *ids.entry(name).or_insert(next)
    };
    let mut lines = Vec::new();
    for line in input.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        let me = id(w[0]);
        let def = match w.as_slice() {
            [_, "is", "at", p] => {
                let (x, y) = pair(p);
                Def::At(x, y)
            }
            [_, "is", d, "from", o] => {
                let (dx, dy) = pair(d);
                Def::Offset(id(o), dx, dy)
            }
            [_, "is", "between", a, "and", b] => Def::Between(id(a), id(b)),
            _ => panic!("bad line: {line}"),
        };
        lines.push((me, def));
    }
    (ids, lines)
}

/// Returns name -> index, plus each index's definition; a location that's referenced but never
/// defined (H) stays None. If a name is defined more than once, the last definition wins.
fn parse(input: &str) -> (HashMap<&str, usize>, Vec<Option<Def>>) {
    let (ids, lines) = parse_lines(input);
    let mut defs = vec![None; ids.len()];
    for (me, def) in lines {
        defs[me] = Some(def);
    }
    (ids, defs)
}

pub fn solve_topo(input: &str, target: &str) -> String {
    let (ids, defs) = parse(input);
    let n = defs.len();

    // number of remaining dependencies for each node
    let mut remaining = vec![usize::MAX; n];

    // the dependents for each node
    let mut dependents = vec![Vec::new(); n];
    let mut queue = VecDeque::new();
    for (i, d) in defs.iter().enumerate() {
        let deps: Vec<usize> = match d {
            None => continue,
            Some(Def::At(..)) => vec![],
            Some(Def::Offset(o, ..)) => vec![*o],
            Some(Def::Between(a, b)) => vec![*a, *b],
        };
        remaining[i] = deps.len();
        for dep in deps {
            dependents[dep].push(i);
        }
        if remaining[i] == 0 {
            queue.push_back(i);
        }
    }
    let mut pos = vec![(0i64, 0i64); n];
    while let Some(i) = queue.pop_front() {
        pos[i] = match defs[i].unwrap() {
            Def::At(x, y) => (x, y),
            Def::Offset(o, dx, dy) => (pos[o].0 + dx, pos[o].1 + dy),
            Def::Between(a, b) => (
                (pos[a].0 + pos[b].0).div_euclid(2),
                (pos[a].1 + pos[b].1).div_euclid(2),
            ),
        };
        for &d in &dependents[i] {
            remaining[d] -= 1;
            if remaining[d] == 0 {
                queue.push_back(d);
            }
        }
    }
    let s = ids[target];
    println!("nodes remaining: {}", remaining[s]);
    println!("dependents: {:?}", dependents[s]);

    assert_eq!(remaining[s], 0, "{target} unresolvable");
    format!("{},{}", pos[s].0, pos[s].1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let input: &str = "A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B";
        let result = solve_part1(input);
        assert_eq!(result, "10185,13797".to_string());
        assert_eq!(solve_linear(input, "SHOVEL"), "10185,13797");
    }
}
