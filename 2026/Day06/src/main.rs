use std::collections::HashMap;
use std::collections::HashSet;
use std::collections::VecDeque;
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

fn part1(input: &str) -> usize {
    // Build adj list
    let mut adj_list: HashMap<usize, HashSet<usize>> = HashMap::new();
    for line in input.lines() {
        let values: Vec<usize> = line.split(['-', ',']).map(|x| x.parse().unwrap()).collect();
        for i in 1..values.len() {
            adj_list.entry(values[0]).or_default().insert(values[i]);
            adj_list.entry(values[i]).or_default().insert(values[0]);
        }
    }

    // Find corners and add super source connected to corners
    let ss_id = adj_list.keys().max().unwrap() + 1;
    let ss_neighbours = adj_list
        .iter()
        .filter(|(_, neighbours)| neighbours.len() == 2)
        .map(|(&vertex, _)| vertex)
        .collect();
    adj_list.insert(ss_id, ss_neighbours);

    // Run BFS for ss, storing distances for each node
    let mut distances: HashMap<usize, usize> = HashMap::new();
    distances.insert(ss_id, 0);
    let mut queue = VecDeque::new();
    queue.push_back(ss_id);
    while let Some(u) = queue.pop_front() {
        for &v in &adj_list[&u] {
            if !distances.contains_key(&v) {
                distances.insert(v, distances[&u] + 1);
                queue.push_back(v);
            }
        }
    }

    // Get node with max distance
    let &center_node = distances
        .iter()
        .max_by_key(|(_, v)| *v)
        .map(|(k, _)| k)
        .unwrap();

    return center_node;
}

fn part2(input: &str) -> usize {
    // Build adj list
    let mut adj_list: HashMap<usize, HashSet<usize>> = HashMap::new();
    for line in input.lines() {
        let values: Vec<usize> = line.split(['-', ',']).map(|x| x.parse().unwrap()).collect();
        for i in 1..values.len() {
            adj_list.entry(values[0]).or_default().insert(values[i]);
            adj_list.entry(values[i]).or_default().insert(values[0]);
        }
    }

    // Run BFS from 1, storing distances for each node
    let mut distances: HashMap<usize, usize> = HashMap::new();
    distances.insert(1, 0);
    let mut queue = VecDeque::new();
    queue.push_back(1);
    while let Some(u) = queue.pop_front() {
        for &v in &adj_list[&u] {
            if !distances.contains_key(&v) {
                distances.insert(v, distances[&u] + 1);
                queue.push_back(v);
            }
        }
    }


    let mut distances2: HashMap<usize, usize> = HashMap::new();
    distances2.insert(2, 0);
    let mut queue2 = VecDeque::new();
    queue2.push_back(2);
    while let Some(u) = queue2.pop_front() {
        for &v in &adj_list[&u] {
            if !distances2.contains_key(&v) {
                distances2.insert(v, distances2[&u] + 1);
                queue2.push_back(v);
            }
        }
    }

    let mut distances3: HashMap<usize, usize> = HashMap::new();
    distances3.insert(3, 0);
    let mut queue3 = VecDeque::new();
    queue3.push_back(3);
    while let Some(u) = queue3.pop_front() {
        for &v in &adj_list[&u] {
            if !distances3.contains_key(&v) {
                distances3.insert(v, distances3[&u] + 1);
                queue3.push_back(v);
            }
        }
    }

    for &u in distances.keys() {
        if distances[&u] == 29 && distances2[&u] == 30 && distances3[&u] == 33 {
            println!("{u}");
        }
    }

    let mut distances4: HashMap<usize, usize> = HashMap::new();
    distances4.insert(2026, 0);
    let mut queue4 = VecDeque::new();
    queue4.push_back(2026);
    while let Some(u) = queue4.pop_front() {
        for &v in &adj_list[&u] {
            if !distances4.contains_key(&v) {
                distances4.insert(v, distances4[&u] + 1);
                queue4.push_back(v);
            }
        }
    }


    // Get 2026 node distance
    return distances4[&1305];
}