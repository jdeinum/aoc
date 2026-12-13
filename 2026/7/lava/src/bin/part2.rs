use lava::solve_part2;

fn main() {
    let input = std::fs::read_to_string("input.txt").unwrap();
    let res = solve_part2(input.trim());
    println!("res: {res}");
}
