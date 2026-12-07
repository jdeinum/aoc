#![feature(string_remove_matches)]
use instructions::part1;

fn main() {
    let mut s = std::fs::read_to_string("input.txt").unwrap();
    s.remove_matches('\n');

    let res = part1(s.trim());
    println!("res: {res}");
}
