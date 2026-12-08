use std::collections::{HashMap, HashSet};

/// this is a state exploration problem, we start at 0, and can choose any of the buttons that
/// advance us to the next state. We find all states that you can move to from 0, call that
/// states[1], then you find all states states[2] that you can reach by pressing a button from any
/// state in s[1], you repeat that until but not including states[4], then return
/// states[0]..states[4].
pub fn solve_part1(input: &str) -> u64 {
    let mut reachable: HashMap<u64, HashSet<u64>> = HashMap::new();
    reachable.insert(0, HashSet::from([0]));

    // for each of these, take all of the values you could get to in the previous pass, apply any of
    // the buttons, and then add that to the set
    for i in 1..4 {
        let mut entry = reachable.entry(i).or_default();
        let previous_entry = reachable
            .get(&(i - 1))
            .expect("should have already seen this entry");

        for element in previous_entry {

            // try every button, and add it to our entry
        }
    }

    reachable
        .values()
        .fold(HashSet::<u64>::new(), |mut acc, x| {
            acc.extend(x);
            acc
        })
        .len() as u64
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
}
