use std::collections::{HashMap, VecDeque};

/// I think this is a topological sort problem? I think DP also works here and has the benefit of
/// avoiding more work. I'll still to topo sort.
pub fn solve_part1(input: &str) -> String {
    solve_topo(input)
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

/// Returns name -> index, plus each index's definition.
/// A name gets an index the first time it appears anywhere, including on the
/// right-hand side, so a location that's referenced but never defined (H) stays None.
fn parse(input: &str) -> (HashMap<&str, usize>, Vec<Option<Def>>) {
    let mut ids: HashMap<&str, usize> = HashMap::new();
    let mut defs: Vec<Option<Def>> = Vec::new();
    let mut id = |name, defs: &mut Vec<Option<Def>>| {
        *ids.entry(name).or_insert_with(|| {
            defs.push(None);
            defs.len() - 1
        })
    };
    for line in input.lines() {
        let w: Vec<&str> = line.split_whitespace().collect();
        let me = id(w[0], &mut defs);
        let def = match w.as_slice() {
            [_, "is", "at", p] => {
                let (x, y) = pair(p);
                Def::At(x, y)
            }
            [_, "is", d, "from", o] => {
                let (dx, dy) = pair(d);
                Def::Offset(id(o, &mut defs), dx, dy)
            }
            [_, "is", "between", a, "and", b] => Def::Between(id(a, &mut defs), id(b, &mut defs)),
            _ => panic!("bad line: {line}"),
        };
        defs[me] = Some(def);
    }
    (ids, defs)
}

pub fn solve_topo(input: &str) -> String {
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
    let s = ids["SHOVEL"];
    assert_eq!(remaining[s], 0, "SHOVEL unresolvable");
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
    }
}
