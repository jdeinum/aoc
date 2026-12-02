use common::run_most_common;
fn main() {
    let s = std::fs::read_to_string("input.txt").unwrap();
    println!("{}", run_most_common(&s))
}
