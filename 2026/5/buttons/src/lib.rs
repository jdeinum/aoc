/// this is a state exploration problem, we start at 0, and can choose any of the buttons that
/// advance us to the next state. We find all states that you can move to from 0, call that
/// states[1], then you find all states states[2] that you can reach by pressing a button from any
/// state in s[1], you repeat that until but not including states[4], then return
/// states[0]..states[4].
pub fn solve_part1(input: &str) -> u64 {
    todo!()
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
