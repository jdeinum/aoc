pub fn solve_part1(input: &str) -> String {
    let (seed, start, length) = parse(input);

    let mut password = seed.clone();

    // keep going until we reach the desired length
    for n in 1.. {
        if password.len() > start + length {
            break;
        }

        // find the characters, and add them to the end of the current string
        let chars: Vec<char> = password[n..n + n].chars().rev().collect();
        password.extend(chars);
    }

    password[start..start + length].to_string()
}

/// Returns (seed, start, length)
fn parse(input: &str) -> (String, usize, usize) {
    let lines: Vec<&str> = input.split("\n").collect();

    let seed = lines[0].split(":").skip(1).next().unwrap().to_string();

    let start: usize = lines[1]
        .split(":")
        .skip(1)
        .next()
        .unwrap()
        .trim()
        .parse()
        .unwrap();

    let length: usize = lines[2]
        .split(":")
        .skip(1)
        .next()
        .unwrap()
        .trim()
        .parse()
        .unwrap();

    (seed, start, length)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part1() {
        let input: &str = "Seed: abcde
Password start: 60
Password length: 8";

        let result = solve_part1(input);
        assert_eq!(result, "dceacbed".to_string());
    }
}
