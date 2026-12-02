use std::fs::{File, OpenOptions};
use std::io::{self, BufRead};
use std::path::Path;

const MAX_NUM: usize = 99;
const MIN_NUM: usize = 0;

struct Robot {
    position: usize,
    total_distance: usize,
    total_cycles: usize,
}
impl Robot {
    fn new() -> Self {
        Robot {
            position: 0,
            total_distance: 0,
            total_cycles: 0,
        }
    }

    fn short_travel(&mut self, num: usize) -> usize{
    
        if num == self.position{
            return 6;
        }
        let distance = (6 + num as i32 - self.position as i32) as usize % 6;
        self.position = (self.position + distance) % 6;
        return distance
    }

    fn full_travel(&mut self, program: &[usize]) {
        println!("current position: {}", self.position);
        for color in program{
            let distance = self.short_travel(*color);
            self.total_distance += distance;
            println!("color {} - current pos {} - current distance {} - incremental distance {}", 
                color, self.position, distance, self.total_distance)
        }
            
    }

    fn rearrangement(&mut self, program: &mut Vec<usize>) {
        //println!("current position: {}", self.position);
        let mut actual_position = self.position;
        let mut total_distance = 0;
        let mut new_program: Vec<usize> = program.clone();
        //println!("program: {:?}", program);
        while program.len() > 0 {
            let mut distances: Vec<(usize, usize)> = program.iter().enumerate().map(
                |(i, &color)| {
                    self.position = actual_position;
                    (i, self.short_travel(color)) //num, distance
                }
            ).collect();
            distances.sort_by(|a, b| b.1.cmp(&a.1));
            //println!("distances: {:?}", distances);

            let (pos, max_distance) = distances[0];
            actual_position = program[pos];
            
            new_program = program[0..pos].to_vec();
            new_program.append(&mut program[pos+1..program.len()].to_vec());
            //println!("new_program: {:?}", new_program);
            *program = new_program.clone();
            total_distance += max_distance;
            
        }
        self.total_distance = total_distance;
            
    }

}



pub fn read_document(file_path: &str) -> io::Result<Vec<usize>> {
    let path = Path::new(file_path);
    let file = File::open(&path)?;
    let reader = io::BufReader::new(file);

    let mut results = Vec::new();
    for line in reader.lines() {
        let line_str = line?;
        for c in line_str.chars() {
            match c {
                'r' => {
                    results.push(0);
                }
                'o' => {
                    results.push(1);
                }
                'y' => {
                    results.push(2);
                }
                'g' => {
                    results.push(3);
                }
                'b' => {
                    results.push(4);
                }
                'v' => {
                    results.push(5);
                }
                _ => {
                    eprintln!("Unexpected character: {}", c);
                }
            }
        }
    }

    Ok(results)
}

fn test1(){
    
    let programs = vec!["obbvb", "roygbr", "vbgyor", "vvvvvv"];
    let num_version = vec![vec![1, 4, 4, 5, 4], vec![0, 1, 2, 3, 4, 5], vec![5, 4, 3, 2, 1, 0], vec![5, 5, 5, 5, 5, 5]];
    
    let mut count = 0;
    for p in num_version {
        let mut instruction = Robot::new();
        instruction.full_travel(&p);
        println!("program {} :total distance: {}", programs[count], instruction.total_distance);
        count +=1;
    }
    // 16 11 30 35 
}

fn test(){
    
    //let programs = vec!["obbvb", "roygbr", "vbgyor", "vvvvvv"];
    //let num_version = vec![vec![1, 4, 4, 5, 4], vec![0, 1, 2, 3, 4, 5], vec![5, 4, 3, 2, 1, 0], vec![5, 5, 5, 5, 5, 5]];
    
    let programs = vec!["rybryb", "vrvbvg", "groovyyoyo", "roygbvroygbvroygbv"];
    //R->0, o->1, y->2, g->3, b->4, v->5
    let num_version = vec![vec![0, 2, 4, 0, 2, 4], vec![5, 0, 5, 4, 5, 3], vec![3, 0, 1, 1, 5, 2, 2, 1, 2, 1], vec![0, 1, 2, 3, 4, 5, 0, 1, 2, 3, 4, 5, 0, 1, 2, 3, 4, 5]];
    let mut count = 0;
    for mut p in num_version {
        let mut instruction = Robot::new();
        instruction.rearrangement(&mut p);
        println!("program {} :total distance: {}", programs[count], instruction.total_distance);
        count +=1;
    }
    // 16 11 30 35
}

fn main() {

    let file_path = std::env::args().nth(1).expect("no pattern given");
    if file_path=="try"{
        test();
        return;
    }

    let mut program = read_document(&file_path).expect("Failed to read document");
    let mut instruction = Robot::new();
    println!("Robot position: ({}), Total Distance: {}, Total Cycles: {}", 
        instruction.position, instruction.total_distance, instruction.total_cycles);
    instruction.rearrangement(&mut program);
    println!("total distance: {}",  instruction.total_distance);

}
