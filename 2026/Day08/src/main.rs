use std::collections::HashMap;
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

fn part1(input: &str) -> String {
    let lines: Vec<&str> = input.lines().map(|x| x.split(": ").last().unwrap()).collect();
    let seed = lines[0].to_string();
    let password_start: usize = lines[1].parse().unwrap();
    let password_length: usize = lines[2].parse().unwrap();
    let s = seed.len() as f64;
    let l = (password_start + password_length) as f64;
    let n = (((8.*l - 8.*s + 1.).sqrt() - 1.)/2.).ceil() as usize;
    let mut pass_string: Vec<char> = seed.chars().collect();
    for i in 0..n {
        let mut slice = pass_string[i..2*i+1].to_vec();
        slice.reverse();
        pass_string.extend(slice.iter());
    }
    return pass_string[password_start-1..password_start-1+password_length].iter().collect();
}

fn part2(input: &str) -> String {
    let lines: Vec<&str> = input.lines().map(|x| x.split(": ").last().unwrap()).collect();
    let seed: Vec<char> = lines[0].chars().collect();
    let mut password_start: usize = lines[1].parse().unwrap();
    password_start += 100000000000000;
    let password_length: usize = lines[2].parse().unwrap();
    let s = seed.len();

    // Define DP table
    let mut dp: HashMap<usize, char> = HashMap::new();

    // Define base cases
    for i in 0..s {
        dp.insert(i, seed[i]);
    }
    return ((password_start - 1)..(password_start - 1 + password_length)).map(|i| get_dp(i, &mut dp, s)).collect::<String>();
}

fn get_dp(i: usize, dp: &mut HashMap<usize, char>, s: usize) -> char {
    if !dp.contains_key(&i) {
        let k = (((8.*((i - s) as f64) + 9.).sqrt() - 1.)/2.).ceil() as usize;
        let j = s + k*(k+3)/2 - i - 2;
        let val = get_dp(j, dp, s);
        dp.insert(i, val);
    }
    return dp[&i];
}
