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
    // Parse input list of IDs
    let ids: Vec<i32> = input
        .lines()
        .map(|line| line.parse().unwrap())
        .collect();

    // Put values in a dictionary
    let mut freqs = HashMap::new();
    for id in ids {
        let count = freqs.entry(id).or_insert(0);
        *count += 1;
    }

    // Get the three most common IDs
    let mut common_ids = [0; 3];
    for i in 0..3 {
        // Find key with largest freq
        let mut max_key=0;
        let mut max_freq = 0;
        for (&key, &freq) in &freqs {
            if freq > max_freq {
                max_key = key;
                max_freq = freq;
            }
        }
        common_ids[i] = max_key;
        freqs.remove(&max_key);
    }
    return common_ids[0]*common_ids[1]*common_ids[2];
}

fn part2(input: &str) -> i32 {
    // Parse input list of IDs
    let ids: Vec<i32> = input
        .lines()
        .map(|line| line.parse().unwrap())
        .collect();

    // Put values in a dictionary
    let mut freqs = HashMap::new();
    for id in ids {
        let count = freqs.entry(id).or_insert(0);
        *count += 1;
    }

    // Get the three least common IDs
    let mut common_ids = [0; 3];
    for i in 0..3 {
        // Find key with largest freq
        let mut min_key=0;
        let mut min_freq = freqs.len();
        for (&key, &freq) in &freqs {
            if freq < min_freq {
                min_key = key;
                min_freq = freq;
            }
        }
        common_ids[i] = min_key;
        freqs.remove(&min_key);
    }
    return common_ids[0]*common_ids[1]*common_ids[2];
}