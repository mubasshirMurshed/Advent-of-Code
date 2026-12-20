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
    let wp: HashMap<char, i32> = HashMap::from([
        ('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5),
    ]);
    let mut distance = 0;
    let mut current = 'r';
    for next in input.chars() {
        distance += (wp[&next] - wp[&current] - 1).rem_euclid(6) + 1;
        current = next;
    }
    return distance;
}

fn part2(input: &str) -> i32 {
    let wp: HashMap<char, i32> = HashMap::from([
        ('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5),
    ]);
    let mut freqs: HashMap<char, i32> = HashMap::new();
    for element in input.chars() {
        let count: &mut i32 = freqs.entry(element).or_insert(0);
        *count += 1;
    }
    let mut distance: i32 = 0;
    let mut current = 'r';
    for c in ['r', 'v', 'b', 'g', 'y', 'o'] {
        if !freqs.contains_key(&c) {
            continue;
        }

        // Transition to new waypoint
        if current != c {
            distance += (wp[&c] - wp[&current] - 1).rem_euclid(6) + 1;
            current = c;
        }

        // Duplicate waypoints
        if c == 'r' {
            distance += 6*freqs[&current];
        } else {
            distance += 6*(freqs[&current] - 1);
        }
    }

    return distance;
}