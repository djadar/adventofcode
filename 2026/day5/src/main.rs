use std::fs::{File, OpenOptions};
use std::io::{self, BufRead};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum buttons {
    A(usize), // append A
    A_star(usize), // multiply by A
    A_divide(usize), // divide by A
    AtoB(usize, usize), // change digit A to B
    OCT, // base 8 conversion
    BKSP, // remove rightmost digit
}

fn en_base_8(mut n: u64) -> Vec<u8> {
    if n == 0 {
        return vec![0];
    }

    let mut chiffres = Vec::new();
    while n > 0 {
        chiffres.push((n % 8) as u8);
        n /= 8;
    }
    chiffres.reverse();
    chiffres
}

fn button_to_action(start: usize, button: buttons) -> usize {
    match button {
        buttons::A(n) => start*10 + n,
        buttons::A_star(n) => start * n,
        buttons::A_divide(n) => start / n,
        buttons::AtoB(a, b) => 
{
            let mut result = 0;
            let mut multiplier = 1;
            let mut temp_start = start;
            if temp_start == 0 && a == 0 {
                return b;
            }
            while temp_start > 0 {
                let digit = temp_start % 10;
                if digit == a {
                    result += b * multiplier;
                } else {
                    result += digit * multiplier;
                }
                multiplier *= 10;
                temp_start /= 10;
            }
            result
        },
        buttons::OCT => {
            /* let octal = format!("{:o}", start);
            usize::from_str_radix(&octal, 8).unwrap_or(start) */
            en_base_8(start as u64).iter().fold(0, |acc, &digit| acc * 10 + digit as usize)
        },
        buttons::BKSP => start / 10,
    }
}

fn suit_of_numbers(numbers: &[buttons]) -> usize {
    let mut start = 0;
    
    for button in numbers {
        let mut result = button_to_action(start, button.clone());
        //println!("Button: {:?}, Start: {}, Result: {}", button, start, result);
        start = result;
    }
    println!("numbers {:?} ---> {}", numbers, start);
    start
}

fn generer_exhaustif<T: Clone>(
    numbers: &[T],
    taille_cible: usize,
    current: &mut Vec<T>,
    result: &mut Vec<Vec<T>>,
) {
    if current.len() == taille_cible {
        result.push(current.clone());
        return;
    }

    // On repart toujours de 0 pour tester absolument toutes les positions possibles
    for item in numbers {
        current.push(item.clone());
        generer_exhaustif(numbers, taille_cible, current, result);
        current.pop();
    }
}

fn sum_of_numbers(listofbuttons: &[buttons]) -> usize {
    
    //combinaisons de 1, 2 et 3 boutons avec repetitions et sans ordre
    let mut combinaisons = Vec::new();
    for taille in 1..=3 {
        let mut current = Vec::new();
        generer_exhaustif(&listofbuttons, taille, &mut current, &mut combinaisons);
    }
    println!("{} combinaisons", combinaisons.len());
    
    // get distincts results
    let mut distinct_results = std::collections::HashSet::new();
    for combinaison in combinaisons {
        let result = suit_of_numbers(&combinaison);
        distinct_results.insert(result);
    }
    // sort distinct_results
    let mut distinct_results: Vec<usize> = distinct_results.into_iter().collect();
    distinct_results.sort();
    println!("({} distinct results): {:?}", distinct_results.len(), distinct_results);
    
    let mut sum = 0;
    for result in distinct_results {
        sum += result;
    }
    sum
}

fn sum_for_any_button_press(listofbuttons: &[buttons]) -> usize {
    
    let mut visited = std::collections::HashSet::new();
    let mut queue = std::collections::VecDeque::new();

    visited.insert(0);
    queue.push_back(0);

    while let Some(current) = queue.pop_front() {
        for button in listofbuttons {
            let next = button_to_action(current, button.clone());
            if next <= 9999 && visited.insert(next) {
                queue.push_back(next);
            }
        }
    }
    println!("visited {} numbers", visited.len());
    
    return visited.iter().sum()
}

pub fn read_document(file_path: &str) -> io::Result<Vec<buttons>> {
    let path = Path::new(file_path);
    let file = File::open(&path)?;
    let reader = io::BufReader::new(file);

    let mut results = Vec::new();
    for line in reader.lines() {
        let line = line?;
        // get each command by slitting by space
        let commands: Vec<&str> = line.split_whitespace().collect();
           
        //println!("Parsed line: {}", line);
        //println!("Parsed commands: {:?} {}", commands, commands.len());

        // convert each command to buttons enum
        for command in commands {
            let button = match command {
                "[oct]" => buttons::OCT,
                "[bksp]" => buttons::BKSP,
                _ => {
                    // check if command is in the form of [n], [*n], [/n], [n->m] and parse accordingly
                    if command.starts_with('[') && command.ends_with(']') {
                        let inner = &command[1..command.len()-1];
                        if inner.contains("->") {
                            let parts: Vec<&str> = inner.split("->").collect();
                            if parts.len() == 2 {
                                let a = parts[0].parse::<usize>().unwrap_or(0);
                                let b = parts[1].parse::<usize>().unwrap_or(0);
                                buttons::AtoB(a, b)
                            } else {
                                continue; // skip invalid command
                            }
                        } else if inner.starts_with('*') {
                            let n = inner[1..].parse::<usize>().unwrap_or(1);
                            buttons::A_star(n)
                        } else if inner.starts_with('/') {
                            let n = inner[1..].parse::<usize>().unwrap_or(1);
                            buttons::A_divide(n)
                        } else {
                            let n = inner.parse::<usize>().unwrap_or(0);
                            buttons::A(n)
                        }
                    } else {
                        continue; // skip invalid command
                    }
                }
            };
            results.push(button);
        }
    }
    println!("Parsed commands: {:?}", results);
    Ok(results)
}

fn test(){
    let list_of_test_suit_of_buttons = vec![
        (vec![buttons::A(9), buttons::OCT, buttons::BKSP], 1),
        (vec![buttons::A(9), buttons::A_divide(2), buttons::A_divide(2)], 2),
        (vec![buttons::A(9), buttons::A_divide(2)], 4),
        (vec![buttons::A(9), buttons::A_star(9), buttons::BKSP], 8),
        (vec![buttons::A(9), buttons::A_star(9),buttons::AtoB(1, 9)], 89),
        (vec![buttons::A(9), buttons::OCT, buttons::A_divide(2)], 5),
        (vec![buttons::A(9), buttons::A_star(9), buttons::A(9)], 819),
        (vec![buttons::AtoB(1, 5)], 0),
    ];
    let mut count = 0;
    for (i, (buttons_list, expected_result)) in list_of_test_suit_of_buttons.iter().enumerate() {
        let result = suit_of_numbers(buttons_list);
        assert_eq!(result, *expected_result, "Test case {} failed: expected {}, got {}", i + 1, expected_result, result);
        count += 1;
    }
    println!("All tests passed! Passed: {}", count);
}

fn main() {

    let file_path = std::env::args().nth(1).expect("no pattern given");
    if file_path=="try"{
        test();
        return;
    }

    let commands = read_document(&file_path).expect("Failed to read document");
    /*let result = sum_of_numbers(&commands);
    println!("Sum of numbers: {}", result);*/
    let result = sum_for_any_button_press(&commands);
    println!("Sum of numbers: {}", result);
}
