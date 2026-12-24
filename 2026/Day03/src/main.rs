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

fn is_valid(grid: &[Vec<char>], x1: usize, y1: usize, x2: usize, y2: usize) -> bool {
    // Assume (x1, y1) and (x2, y2) are verified, check (x1, y2) and (x2, y1)
    return grid[x1][y2] == '#' && grid[x2][y1] == '#';
}

fn part1(input: &str) -> i32 {
    let grid: Vec<Vec<char>> = input
        .lines()
        .map(|line| line.chars().collect())
        .collect();
    let rows = grid.len();
    let cols = grid[0].len();
    
    // Go over every coordinate pair
    let mut count = 0;
    for x1 in 0..rows {
        for y1 in 0..cols {
            if grid[x1][y1] == '.' {
                continue;
            }
            for x2 in x1+1..rows {
                // y2 can be derived if (x1, y1) (x2, y2) form a square
                let y2 = y1 + x2 - x1;
                if y2 >= cols {
                    break;
                }
                if grid[x2][y2] == '.' {
                    continue;
                }
                if is_valid(&grid, x1, y1, x2, y2) {
                    count += 1;
                }
            }
        }
    }
    return count;
}

fn part2(input: &str) -> i32 {
    let grid: Vec<Vec<char>> = input
        .lines()
        .map(|line| line.chars().collect())
        .collect();
    let rows = grid.len();
    let cols = grid[0].len();
    
    // Go over every coordinate pair
    let mut count = 0;
    for x1 in 0..rows {
        for y1 in 0..cols {
            if grid[x1][y1] == '.' {
                continue;
            }
            for x2 in x1..rows {
                for y2 in y1+1..cols {
                    if grid[x2][y2] == '.' {
                        continue;
                    }
                    let x_diff = x2 - x1;
                    let y_diff = y2 - y1;

                    let x3 = x1 + y_diff;
                    let x4 = x2 + y_diff;
                    if y1 < x_diff || y2 < x_diff {
                        continue;
                    }
                    let y3 = y1 - x_diff;
                    let y4 = y2 - x_diff;
                    if x3 < rows && x4 < rows && y3 < cols && y4 < cols {
                        if grid[x3][y3] == '#' && grid[x4][y4] == '#' {
                            count += 1;
                        }
                    }
                }
            }
        }
    }
    return count;
}