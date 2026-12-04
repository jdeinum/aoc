use instructions::part1;

fn main() {
    let s = std::fs::read_to_string("input.txt").unwrap();
    let res = part1(s.trim());
    println!("res: {res}");
}
