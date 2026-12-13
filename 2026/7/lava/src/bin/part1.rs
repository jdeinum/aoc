use lava::solve_part1;

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let res = solve_part1(input.trim());
    println!("res: {res}");
}
