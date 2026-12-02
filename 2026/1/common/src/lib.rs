use itertools::Itertools;
use std::collections::HashMap;

pub fn most_common(s: &str) -> Vec<u64> {
    s.split("\n")
        .filter_map(|x| x.parse::<u64>().ok())
        .fold(HashMap::new(), |mut map, x| {
            *map.entry(x).or_insert(0) += 1;
            map
        })
        .into_iter()
        .sorted_unstable_by(|a, b| b.1.cmp(&a.1))
        .take(3)
        .map(|(a, _)| a)
        .collect()
}

// a lil lazy but its ok, would be better to have one function return an iterator and then each of
// the wrappers just sort and take what they care about
pub fn least_common(s: &str) -> Vec<u64> {
    s.split("\n")
        .filter_map(|x| x.parse::<u64>().ok())
        .fold(HashMap::new(), |mut map, x| {
            *map.entry(x).or_insert(0) += 1;
            map
        })
        .into_iter()
        .sorted_unstable_by(|a, b| b.1.cmp(&a.1).reverse())
        .take(3)
        .map(|(a, _)| a)
        .collect()
}

pub fn run_most_common(input: &str) -> u64 {
    most_common(input).into_iter().product()
}

pub fn run_least_common(input: &str) -> u64 {
    least_common(input).into_iter().product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn most_common() {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!(run_most_common(input), 186276)
    }

    #[test]
    fn least_common() {
        let input = "57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";
        assert_eq!(run_least_common(input), 193050)
    }
}
