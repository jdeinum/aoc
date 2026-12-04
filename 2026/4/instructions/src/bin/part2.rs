use instructions::part2;

fn main() {
    let s = std::fs::read_to_string("input.txt").unwrap();
    let res = part2(s.trim());
    println!("res: {res}");
}
