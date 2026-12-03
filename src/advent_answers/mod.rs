use std::fs::File;
use std::io::{BufRead, BufReader, Seek, SeekFrom};
use std::collections::{BTreeMap, HashMap};

#[warn(unused)]
pub fn day_1_part_1(fd: &File) -> i32 {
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

#[warn(unused)]
pub fn day_1_part_2(fd: &File) -> i32 {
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


#[warn(unused)]
pub fn day_2_part_1(fd: &File) -> u32 {
    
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

#[warn(unused)]
pub fn day_2_part_2(fd: &File) -> u32 {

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


pub fn day_3_part_1(fd: &File) -> u32 {

    let reader = BufReader::new(fd);

    let grid: Vec<String> = reader.lines().into_iter().map(| line | line.expect("Error: Did not read in string")).collect();

    let width: usize = grid.get(0).expect("Couldn't get first line").len();
    let height: usize = grid.len();

    let mut ret: u32 = 0;

    for i in 0..height {
        for j in 0..width {

            let curr_char: char = grid.get(i)
                                        .expect("height out of bounds for original char")
                                        .chars().nth(j)
                                        .expect("width out of bounds for original char");
        
        
            if curr_char != '#' {
                continue;
            }

            for height_off in 1..height {
                let cmp_y = i + height_off;
                if cmp_y >= height {
                    break;
                }
                for width_off in 1..width {
                    let cmp_x = j + width_off;
                    if cmp_x >= width {
                        break;
                    }
                    if width_off < height_off {
                        continue;
                    }
                    if width_off > height_off {
                        break;
                    }

                    let x_shift: char = grid.get(i)
                                        .expect("height out of bounds for original char")
                                        .chars().nth(cmp_x)
                                        .expect("width out of bounds for original char");

                    let y_shift: char = grid.get(cmp_y)
                                        .expect("height out of bounds for original char")
                                        .chars().nth(j)
                                        .expect("width out of bounds for original char");

                    let diag: char = grid.get(cmp_y)
                                        .expect("height out of bounds for original char")
                                        .chars().nth(cmp_x)
                                        .expect("width out of bounds for original char");
                
                    if x_shift == '#' && y_shift == '#' && diag == '#' {
                        ret += 1
                    }
                
                }   
            }
            
        }
    }

    
    return ret;

}



pub fn day_3_part_2(mut fd: &File) -> u32 {

    let mut ret: u32 = 0;

    ret += day_3_part_1(&fd);


    let _seek = fd.seek(SeekFrom::Start(0)).expect("Couldnt seek back file");

    let reader = BufReader::new(fd);

    let grid: Vec<String> = reader.lines().into_iter().map(| line | line.expect("Error: Did not read in string")).collect();

    let width: usize = grid.get(0).expect("Couldn't get first line").len();
    let height: usize = grid.len();

    for i in 0..height {
        for j in 0..width {
            let curr_char: char = grid.get(i)
                                        .expect("height out of bounds for original char")
                                        .chars().nth(j)
                                        .expect("width out of bounds for original char");
        
        
            if curr_char != '#' {
                continue;
            }

             for height_off in 1..height {
                let y_idx_1 = i + height_off;
                if y_idx_1 >= height {
                    break;
                }
                
                for width_off in 1..width {
                    let x_idx_1 = j + width_off;
                    let y_idx_2 = y_idx_1 + width_off;
                    
                    if y_idx_2 >= height || x_idx_1 >= width {
                        break;
                    }

                    if height_off > x_idx_1 || height_off >= y_idx_2 {
                        break;
                    }

                    let x_idx_2 = x_idx_1 - height_off;
                    let y_idx_3 = y_idx_2 - height_off;

                    if width_off > x_idx_2 {
                        break;
                    }

                    let x_idx_3 = x_idx_2 - width_off;


                    let shift_1: char = grid.get(y_idx_1)
                                        .expect("height out of bounds for original char")
                                        .chars().nth(x_idx_1)
                                        .expect("width out of bounds for original char");
                    let shift_2: char = grid.get(y_idx_2)
                                        .expect("height out of bounds for original char")
                                        .chars().nth(x_idx_2)
                                        .expect("width out of bounds for original char");

                    let shift_3: char = grid.get(y_idx_3)
                                        .expect("height out of bounds for original char")
                                        .chars().nth(x_idx_3)
                                        .expect("width out of bounds for original char");


                    if shift_1 == '#' && shift_2 == '#' && shift_3 == '#' {
                        ret += 1;
                    }
                
                }   
            }
           

        }
    }

    
    return ret;

}