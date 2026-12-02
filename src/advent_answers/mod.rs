use std::fs::File;
use std::hash::Hash;
use std::io::{BufRead, BufReader};
use std::collections::{BTreeMap, HashMap};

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

#[warn(dead_code)]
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


#[warn(dead_code)]
pub fn day_2_part_1(fd: File) -> u32 {
    
    let scores: HashMap<char, i32> = HashMap::from([
        ('r', 0),
        ('o', 1),
        ('y', 2),
        ('g', 3),
        ('b', 4),
        ('v', 5)
    ]);

    let mut dist: u32 = 0;

    let mut curr_char = 'r';

    let reader = BufReader::new(fd);

    for line in reader.lines() {
        for ch in line.expect("Invalid Line").chars() {
            let dist_1: &i32 = scores.get(&curr_char).expect("Invalid first character to look up in robot program");
            let dist_2: &i32 = scores.get(&ch).expect("Invalid second character to look up in robot program");
            let dist_delta: u32  =((*dist_2 as i64 - *dist_1  as i64).rem_euclid(6)) as u32;
            dist += dist_delta;
            if dist_delta == 0 {
                dist += 6;
            }
            println!("Distance Delta: {}", dist);
            curr_char = ch;
        }
    }
    
    return dist;

}

pub fn day_2_part_2(fd: File) -> u32 {

    let reader = BufReader::new(fd);

    let mut map: HashMap<char, u32> = HashMap::new();

    for line in reader.lines() {
        for ch in line.expect("Invalid Line").chars() {
            *map.entry(ch).or_insert(0)+=1
        }
    }

    // A quick ctrl + F shows my input does NOT have a b input. Knowing this, we need the math to be generalizable

    let dist: u32 = map.values()
                        .map(|v| *v * 6)
                        .sum::<u32>() + 
                        (map.len() as u32 - 1) * 5 - 1 -  // Math for how much to add to skip forward to next letter (starting at r)
                        (6 * (map.len() as u32 - 1));   // Math for how much to subtract the skip forward by to account for next letter

    return dist;

}