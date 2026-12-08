use buttons::solve_part2;

fn main() {
    let s = std::fs::read_to_string("input.txt").unwrap();
    let res = solve_part2(&s);
    println!("res: {res}");
}
