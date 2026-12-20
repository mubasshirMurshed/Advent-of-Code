use std::env;
use std::fs;
use std::collections::HashMap;

fn main() {
    let filename = env::args()
        .nth(1)
        .unwrap_or_else(|| "input.txt".to_string());

    let input = fs::read_to_string(&filename)
        .expect("Failed to read file");

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn part1(input: &str) -> i32 {   
    return 0;
}

fn part2(input: &str) -> i32 {
    return 0;
}