use std::env;
use std::fs;

fn main() {
    let filename = env::args()
        .nth(1)
        .unwrap_or_else(|| "input.txt".to_string());

    let input = fs::read_to_string(&filename)
        .expect("Failed to read file");

    println!("Part 1: {}", part1(&input));
    println!("Part 2: {}", part2(&input));
}

fn minimum_length_cycle(inst: &[char]) -> usize {
    for i in 1..inst.len() {
        // Try out inst[0..i-1] as the repeated prefix
        let mut prefix = inst[0..i].to_vec();
        let mut reached_end = true;
        for j in i..inst.len() {
            let k = j % i;
            // Compare prefix[k] with inst[j], if '?', set it if needed, break on mismatches
            if inst[j] != '?' {
                if prefix[k] == '?' {
                    prefix[k] = inst[j];
                } else if prefix[k] != inst[j] {
                    reached_end = false;
                    break;
                }
            }
        }
        if reached_end {
            return i;
        }
    }
    return inst.len();
}

fn part1(input: &str) -> usize {
    let mut total = 0;
    for line in input.lines() {
        let inst: Vec<char> = line.chars().collect();
        total += minimum_length_cycle(&inst);
    }
    return total;
}

fn part2(input: &str) -> usize {
    let combined_input: Vec<char> = input.chars().filter(|c| !c.is_whitespace()).collect();
    return minimum_length_cycle(&combined_input);
}
