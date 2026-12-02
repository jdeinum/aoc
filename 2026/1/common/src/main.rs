use common::run;
fn main() {
    let s = std::fs::read_to_string("input.txt").unwrap();
    println!("{}", run(&s))
}
