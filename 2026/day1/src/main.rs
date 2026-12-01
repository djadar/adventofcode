use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

/// Returns the three most frequent IDs, most common first.
pub fn three_most_commons(list_of_ids: &[usize]) -> (usize, usize, usize) {
    let mut counts: HashMap<usize, usize> = HashMap::new();
    for &id in list_of_ids {
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut entries: Vec<(usize, usize)> = counts.into_iter().collect();
    // Sort by count descending, then by id ascending.
    entries.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    println!("{:?}", entries);

    assert!(entries.len() >= 3, "need at least 3 distinct IDs, got {}", entries.len());
    (entries[0].0, entries[1].0, entries[2].0)
}

/// Returns the three least frequent IDs, least common first.
pub fn three_least_commons(list_of_ids: &[usize]) -> (usize, usize, usize) {
    let mut counts: HashMap<usize, usize> = HashMap::new();
    for &id in list_of_ids {
        *counts.entry(id).or_insert(0) += 1;
    }

    let mut entries: Vec<(usize, usize)> = counts.into_iter().collect();
    // Sort by count ascending, then by id ascending.
    entries.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
    println!("{:?}", entries);

    assert!(entries.len() >= 3, "need at least 3 distinct IDs, got {}", entries.len());
    (entries[0].0, entries[1].0, entries[2].0)
}

pub fn read_document(file_path: &str) -> io::Result<Vec<usize>> {
    let file = File::open(Path::new(file_path))?;
    let reader = io::BufReader::new(file);

    let mut list_ids = Vec::new();
    for line in reader.lines() {
        let line = line?;
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        match line.parse::<usize>() {
            Ok(num) => list_ids.push(num),
            Err(e) => eprintln!("Error parsing number {:?}: {}", line, e),
        }
    }

    Ok(list_ids)
}

fn main() {
    let file_path = std::env::args().nth(1).expect("usage: day1 <input-file>");

    let list_of_ids = read_document(&file_path).expect("Failed to read document");
    let (gz, cp, ap) = three_most_commons(&list_of_ids);
    let result = gz * cp * ap;
    println!("Final result: {} * {} * {} = {}", gz, cp, ap, result);

    let (gz, cp, ap) = three_least_commons(&list_of_ids);
    let result = gz * cp * ap;
    println!("Final result: {} * {} * {} = {}", gz, cp, ap, result);
}
