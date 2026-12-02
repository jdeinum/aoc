use waypoint::run_part_1;
fn main() {
    let input = std::fs::read_to_string("input1.txt").unwrap();
    println!("res: {:?}", run_part_1(input.trim()))
}
