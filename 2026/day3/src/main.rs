use std::fs::{File, OpenOptions};
use std::io::{self, BufRead};
use std::path::Path;

const MAX_NUM: usize = 99;
const MIN_NUM: usize = 0;

pub fn count_squares_without_rotation(map: Vec<(usize,usize)>) -> usize {
    let mut number_squares = 0;
    println!("{:?}", map);
    for &(x,y) in &map {
        let mut delta=1;
        while x+delta <= map.len() && y+delta <= map.len(){ //&& !found_square {
            
            if map.contains(&(x+delta, y)) && 
                map.contains(&(x+delta, y+delta)) &&
                map.contains(&(x, y+delta)) {
                    number_squares+=1;
                    /* println!("Found {:?}, {:?} and {:?}", 
                    (x, y+delta), (x+delta, y), (x+delta, y+delta)); */
                }
            delta +=1;
        }
    }
    return number_squares
}

pub fn check_quare(map: Vec<(usize,usize)>, corners: Vec<(usize,usize)>) -> bool {
    let mut is_square = true;
    for &(x,y) in &corners {
        is_square = is_square && map.contains(&(x,y));
    }
    return is_square
}
pub fn count_squares(map: Vec<(usize,usize)>) -> usize {
    let mut number_squares = 0;
    println!("{:?}", map);
    let (size,_) = map[map.len()-1];
    for &(x,y) in &map.clone() {
        let mut delta=1;
        println!("point ({},{})", x,y);
        while x+delta <= size && y+delta <= size{ 
            if map.contains(&(x+delta, y)) && 
                map.contains(&(x+delta, y+delta)) &&
                map.contains(&(x, y+delta)) {
                    number_squares+=1;
                    //println!("base ({},{}) , ({},{}) and ({},{})" , x+delta, y, x+delta, y+delta, x, y+delta);
                }
            let mut rotx=1;
            while x+delta+rotx <= size && rotx <= y{
                let new_corners = vec![(x+delta, y-rotx), (x+delta+rotx, y+delta-rotx), (x+rotx, y+delta)];
                if check_quare(map.clone(), new_corners) {
                    number_squares+=1;
                    //println!("-check ({},{}) , ({},{}) and ({},{})" , x+delta, y-rotx, x+delta+rotx, y+delta-rotx, x+rotx, y+delta);
                }
                rotx+=1;
            }
            
            delta +=1;
        }
    }
    return number_squares
}

pub fn read_document(file_path: &str) -> io::Result<Vec<(usize, usize)>> {
    let path = Path::new(file_path);
    let file = File::open(&path)?;
    let reader = io::BufReader::new(file);

    let mut results = Vec::new();
    let mut count_lines = 0;
    let mut pos_count = 0;
    for line in reader.lines() {
        let line_str = line?;
        // read all #  positions
        pos_count = 0;
        for c in line_str.chars() {
            if c == '#' {
                results.push((count_lines, pos_count));
            }
            pos_count +=1;
        }
        count_lines += 1;
    }
    println!("count_lines = {} post_count = {}", count_lines, pos_count);
    assert!(count_lines == pos_count);
    Ok(results)
}

fn test(){
    
}

fn main() {

    let file_path = std::env::args().nth(1).expect("no pattern given");
    if file_path=="try"{
        test();
        return;
    }

    let map = read_document(&file_path).expect("Failed to read document");
    let result = count_squares(map);
    println!("The number of squares is {}", result);

}
