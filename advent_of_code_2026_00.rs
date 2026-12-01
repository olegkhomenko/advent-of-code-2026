use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let file = File::open("./advent_of_code_2026_00_input.txt").unwrap();
    let reader = BufReader::new(file);

    let mut map: HashMap<i32, i32> = HashMap::new();

    for line in reader.lines() {
        let line = line.unwrap();
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        let number = line.parse::<i32>().unwrap();
        let cur_val = map.get(&number).unwrap_or(&0) + 1;
        map.insert(number, cur_val);
    }

    let mut counts: Vec<(i32, i32)> = map.into_iter().collect();
    counts.sort_by(|a, b| b.1.cmp(&a.1).then(b.0.cmp(&a.0)));

    let top: Vec<(i32, i32)> = counts.into_iter().take(3).collect();
    let product: i64 = top.iter().map(|(number, _)| *number as i64).product();

    for (number, count) in &top {
        println!("{number} appears {count} times");
    }
    println!("{product}");
}
