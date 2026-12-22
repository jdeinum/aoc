pub fn solve_part1(input: &str) -> u64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3
";
        let result = solve_part1(input);
        assert_eq!(result, 6);
    }
}
