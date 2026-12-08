use std::collections::HashSet;

/// this is a state exploration problem, we start at 0, and can choose any of the buttons that
/// advance us to the next state. We find all states that you can move to from 0, call that
/// states[1], then you find all states states[2] that you can reach by pressing a button from any
/// state in s[1], you repeat that until but not including states[4], then return
/// states[0]..states[4].
pub fn solve_part1(input: &str) -> u64 {
    let buttons = parse_buttons(input);
    let mut reachable: Vec<HashSet<u64>> = vec![HashSet::from([0])];

    // for each of these, take all of the values you could get to in the previous pass, apply any of
    // the buttons, and then add that to the set
    for i in 1..4 {
        let entry: HashSet<u64> = reachable[i - 1]
            .iter()
            .flat_map(|&element| buttons.iter().map(move |button| button.apply(element)))
            .collect();
        reachable.push(entry);
    }

    reachable
        .iter()
        .fold(HashSet::<u64>::new(), |mut acc, x| {
            acc.extend(x);
            acc
        })
        .iter()
        .sum()
}

// rather than stop at 4, we keep iterating until the sets don't change, additionally, we don't
// append anything to the set that is bigger than 4 digits
pub fn solve_part2(input: &str) -> u64 {
    let buttons = parse_buttons(input);
    let mut reachable: Vec<HashSet<u64>> = vec![HashSet::from([0])];

    // for each of these, take all of the values you could get to in the previous pass, apply any of
    // the buttons, and then add that to the set
    for i in 1.. {
        let entry: HashSet<u64> = reachable[i - 1]
            .iter()
            .flat_map(|&element| {
                buttons
                    .iter()
                    .map(move |button| button.apply(element))
                    // a little wasteful, a better approach would be in modifying apply, saving
                    // ourselves the extra allocations and iteration
                    .filter(|x| x.to_string().len() < 5)
            })
            .collect();

        reachable.push(entry);

        if reachable[i - 1] == reachable[i] {
            break;
        }
    }

    reachable
        .iter()
        .fold(HashSet::<u64>::new(), |mut acc, x| {
            acc.extend(x);
            acc
        })
        .iter()
        .sum()
}

#[derive(Debug, PartialEq)]
enum Button {
    /// `[A]`: appends A to the display (replaces it if the display is 0)
    Append(String),
    /// `[*A]`: multiplies the display by A
    Mul(u64),
    /// `[/A]`: divides the display by A, rounded down
    Div(u64),
    /// `[A->B]`: replaces every A in the display with B
    Replace(String, String),
    /// `[oct]`: replaces the display with its octal digits
    Oct,
    /// `[bksp]`: removes the rightmost digit
    Bksp,
}

impl Button {
    fn apply(&self, val: u64) -> u64 {
        let s = val.to_string();
        match self {
            Button::Append(a) if val == 0 => a.parse().unwrap(),
            Button::Append(a) => format!("{s}{a}").parse().unwrap(),
            Button::Mul(a) => val * a,
            Button::Div(a) => val / a,
            Button::Replace(a, b) => s.replace(a.as_str(), b).parse().unwrap(),
            Button::Oct => format!("{val:o}").parse().unwrap(),
            Button::Bksp => s[..s.len() - 1].parse().unwrap_or(0),
        }
    }
}

fn parse_button(token: &str) -> Button {
    let inner = token
        .strip_prefix('[')
        .and_then(|t| t.strip_suffix(']'))
        .unwrap_or_else(|| panic!("button should be wrapped in []: {token}"));

    match inner {
        "oct" => Button::Oct,
        "bksp" => Button::Bksp,
        _ => {
            if let Some(a) = inner.strip_prefix('*') {
                Button::Mul(a.parse().expect("invalid multiplier"))
            } else if let Some(a) = inner.strip_prefix('/') {
                Button::Div(a.parse().expect("invalid divisor"))
            } else if let Some((a, b)) = inner.split_once("->") {
                Button::Replace(a.to_string(), b.to_string())
            } else {
                assert!(
                    inner.chars().all(|c| c.is_ascii_digit()),
                    "invalid append button: {token}"
                );
                Button::Append(inner.to_string())
            }
        }
    }
}

fn parse_buttons(input: &str) -> Vec<Button> {
    input.split_whitespace().map(parse_button).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let result = solve_part1(input);
        assert_eq!(result, 4268);
    }

    #[test]
    fn part2() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let result = solve_part2(input);
        assert_eq!(result, 35332647);
    }
}
