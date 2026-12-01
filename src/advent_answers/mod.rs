use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::BTreeMap;

#[warn(dead_code)]
pub fn day_1_part_1(fd: File) -> i32 {
    let reader = BufReader::new(fd);

    let mut counter = BTreeMap::new();

    for line in reader.lines() {
        let line_str: String = line.expect("Read in line is not a valid string");
        let id: i32 = line_str.trim().parse::<i32>().expect("Could not parse line");
        *counter.entry(id).or_insert(0)+=1;
    }

    let mut flipped: Vec<(i32, i32)> = counter.into_iter().map(|(k, v)| (v, k)).collect();
    let mut cnt = 0;
    let mut ret = 1;

    flipped.sort();

    for (_amt, value) in flipped.into_iter().rev() {
        ret *= value;
        cnt+=1;
        if cnt == 3 {
            return ret;
        }
    }

    return ret;

}


pub fn day_1_part_2(fd: File) -> i32 {
    let reader = BufReader::new(fd);

    let mut counter = BTreeMap::new();

    for line in reader.lines() {
        let line_str: String = line.expect("Read in line is not a valid string");
        let id: i32 = line_str.trim().parse::<i32>().expect("Could not parse line");
        *counter.entry(id).or_insert(0)+=1;
    }

    let mut flipped: Vec<(i32, i32)> = counter.into_iter().map(|(k, v)| (v, k)).collect();
    let mut cnt = 0;
    let mut ret = 1;

    flipped.sort();

    for (_amt, value) in flipped.into_iter() {
        ret *= value;
        cnt+=1;
        if cnt == 3 {
            return ret;
        }
    }

    return ret;

}