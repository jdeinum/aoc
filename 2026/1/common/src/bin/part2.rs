use common::run_least_common;
fn main() {
    let s = std::fs::read_to_string("input.txt").unwrap();
    println!("{}", run_least_common(&s))
}
