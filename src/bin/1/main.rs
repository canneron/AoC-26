use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn frequent_nums_most(nums: &Vec<i32>) {
    let mut freq: HashMap<i32, i32> = HashMap::new();
    for num in nums {
        freq.entry(*num)
        .and_modify(|n: &mut i32| *n += 1)
        .or_insert(1);
    }

    let mut count_vec: Vec<(&i32, &i32)> = freq.iter().collect();
    count_vec.sort_by(|a, b| b.1.cmp(a.1));

    // for i in &count_vec {
    //     println!("{}", *i.0)
    // }

    let ans = 
    count_vec.get(0).unwrap().0 
    * count_vec.get(1).unwrap().0 
    * count_vec.get(2).unwrap().0;

    println!("Answer Most: {}", ans)
}

fn frequent_nums_least(nums: &Vec<i32>) {
    let mut freq: HashMap<i32, i32> = HashMap::new();
    for num in nums {
        freq.entry(*num)
        .and_modify(|n: &mut i32| *n += 1)
        .or_insert(1);
    }

    let mut count_vec: Vec<(&i32, &i32)> = freq.iter().collect();
    count_vec.sort_by(|a, b| a.1.cmp(b.1));

    // for i in &count_vec {
    //     println!("{}", *i.0)
    // }

    let ans = 
    count_vec.get(0).unwrap().0 
    * count_vec.get(1).unwrap().0 
    * count_vec.get(2).unwrap().0;

    println!("Answer Least: {}", ans)
}

fn main() {
    // let nums = vec![1, 2, 2, 2, 3, 2 , 4, 4, 1];
    let input = File::open("src/bin/1/input.txt")
        .expect("input.txt should be included in this project");

    let nums: Vec<i32> = BufReader::new(input)
    .lines()
    .map(|line| line.unwrap().trim().parse().unwrap())
    .collect();

    frequent_nums_most(&nums);
    frequent_nums_least(&nums);
}