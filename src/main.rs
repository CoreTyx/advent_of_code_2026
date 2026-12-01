use std::fs::File;
use crate::advent_answers::day_1_part_2;
mod advent_answers;


fn main() {
    let input_file = File::open("./provided_files/day_1_part_1").expect("Unable to read input file");
    
    let ret: i32 = day_1_part_2(input_file);

    println!("Answer: {}", ret);
}
