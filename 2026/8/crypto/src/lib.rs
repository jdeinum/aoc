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

pub fn solve_part2(input: &str) -> String {
    let (seed, start, length) = parse(input);
    let start = start as u64 + 100_000_000_000_000;

    (start..start + length as u64)
        .map(|p| char_at(seed.as_bytes(), p) as char)
        .collect()
}

/// Returns the character at absolute position `p` of the generated string,
/// without building it.
fn char_at(seed: &[u8], mut p: u64) -> u8 {
    let l0 = seed.len() as u64;

    while p >= l0 {
        let q = p - l0;

        // smallest k with k(k+1)/2 > q
        // binary search: hi = 2^31 gives hi(hi+1)/2 ≈ 2^61, well above any
        // q we can see, without overflowing u64
        let (mut lo, mut hi) = (1u64, 1u64 << 31);
        while lo < hi {
            let mid = lo + (hi - lo) / 2;
            if mid * (mid + 1) / 2 > q {
                hi = mid;
            } else {
                lo = mid + 1;
            }
        }
        let k = lo;

        let i = q - (k - 1) * k / 2;
        p = 2 * k - 1 - i;
    }

    seed[p as usize]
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

    #[test]
    fn part2() {
        let input: &str = "Seed: abcde
Password start: 60
Password length: 8";

        let result = solve_part2(input);
        assert_eq!(result, "edebcaac".to_string());
    }
}
