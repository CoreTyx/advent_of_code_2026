use std::fs::File;
use crate::advent_answers::day_3_part_2;
mod advent_answers;


fn main() {
    let mut input_file = File::open("./provided_files/day_3").expect("Unable to read input file");
    
    let ret = day_3_part_2(&input_file);

    println!("Answer: {}", ret);
}
