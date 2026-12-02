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

pub fn run(input: &str) -> u64 {
    most_common(input).into_iter().product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_works() {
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
        assert_eq!(run(input), 186276)
    }
}
