use std::collections::HashMap;
// use std::fs::File;
// use std::io::{BufRead, BufReader};

fn path_distance(steps: &String) {
    let mut char_val: HashMap<char, i32> = HashMap::new();
    char_val.insert('r', 1);
    char_val.insert('o', 2);
    char_val.insert('y', 3);
    char_val.insert('g', 4);
    char_val.insert('b', 5);
    char_val.insert('v', 6);

    let char_list: Vec<&i32> = steps
                                .chars()
                                .map(|a| char_val.get(&a).unwrap())
                                .collect();
    let start = char_val[&'r'];
    let mut count: i32 = (char_list[0] - start + 5) % 6 + 1;

    // windows would be better here
    for i in 0..char_list.len().saturating_sub(1) {
        let curr = char_list[i];
        let next = char_list[i + 1];

        count += (next - curr + 5) % 6 + 1;
    }

    println!("Answer: {}", count)
}

fn longest_path(path: &String) {
    let mut char_val: HashMap<char, i32> = HashMap::new();
    char_val.insert('r', 7);
    char_val.insert('o', 2);
    char_val.insert('y', 3);
    char_val.insert('g', 4);
    char_val.insert('b', 5);
    char_val.insert('v', 6);

    let mut char_list: Vec<&i32> = path
                                .chars()
                                .map(|a| char_val.get(&a).unwrap())
                                .collect();
    char_list.sort_by(|a, b| b.cmp(a));

    
    let start = char_val[&'r'];
    let mut count: i32 = (char_list[0] - start + 5) % 6 + 1;

    // windows would be better here
    for i in 0..char_list.len().saturating_sub(1) {
        let curr = char_list[i];
        let next = char_list[i + 1];

        count += (next - curr + 5) % 6 + 1;
    }

    println!("Answer 2: {}", count)
}   

fn main() {
    let input = include_str!("input.txt").trim();
    // let path = String::from("groovyyoyo");
    path_distance(&String::from(input));
    longest_path(&String::from(input));
}