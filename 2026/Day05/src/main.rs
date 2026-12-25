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

fn enter_num(a: usize) -> Box<dyn Fn(usize) -> usize> {
    return Box::new(move |x| x*10 + a);
}

fn multiply_num(a: usize) -> Box<dyn Fn(usize) -> usize> {
    return Box::new(move |x| x*a);
}

fn divide_num(a: usize) -> Box<dyn Fn(usize) -> usize> {
    return Box::new(move |x| x/a);
}

fn replace_num(a: usize, b: usize) -> Box<dyn Fn(usize) -> usize> {
    let a_str = a.to_string();
    let b_str = b.to_string();
    return Box::new(move |x| {
        x
        .to_string()
        .replace(&a_str, &b_str)
        .parse()
        .unwrap()
    });
}

fn oct(x: usize) -> usize {
    return format!("{:o}", x).parse().unwrap();
}

fn bksp(x: usize) -> usize {
    return x/10;
}

fn parse_command(command: &str) -> Box<dyn Fn(usize) -> usize> {
    let commands_chars: Vec<char> = command.chars().collect();
    if command == "[oct]" {
        return Box::new(oct);
    } else if command == "[bksp]" {
        return Box::new(bksp);
    } else if commands_chars[1] == '*' {
        let num = commands_chars[2..commands_chars.len()-1].iter().collect::<String>().parse().unwrap();
        return multiply_num(num);
    } else if commands_chars[1] == '/' {
        let num = commands_chars[2..commands_chars.len()-1].iter().collect::<String>().parse().unwrap();
        return divide_num(num);
    } else if commands_chars[2] == '-' {
        let num1 = commands_chars[1].to_digit(10).unwrap() as usize;
        let num2 = commands_chars[4].to_digit(10).unwrap() as usize;
        return replace_num(num1, num2);
    } else {
        let num = commands_chars[1..commands_chars.len()-1].iter().collect::<String>().parse().unwrap();
        return enter_num(num);
    }
}

fn part1(input: &str) -> usize {
    let commands: Vec<_> = input
        .split(' ').
        map(parse_command).
        collect();

    // Triple loop over commands, generating and storing resulting numbers in a set
    let mut results = HashSet::from([0]);
    let start: usize = 0;
    for f1 in &commands {
        let result1 = f1(start);
        results.insert(result1);
        for f2 in &commands {
            let result2 = f2(result1);
            results.insert(result2);
            for f3 in &commands {
                let result3 = f3(result2);
                results.insert(result3);
            }
        }
    }
    return results.iter().sum();
}


fn enter_num_2(a: usize) -> Box<dyn Fn(usize) -> usize> {
    return Box::new(move |x| {
        if x >= 1000 {
            return x;
        } else {
            return x*10 + a;
        }
    });
}

fn multiply_num_2(a: usize) -> Box<dyn Fn(usize) -> usize> {
    return Box::new(move |x| {
        if x*a >= 10000 {
            return x;
        } else {
            return x*a;
        }
    });
}

fn oct_2(x: usize) -> usize {
    let result = format!("{:o}", x).parse().unwrap();
    if result >= 10000 {
        return x;
    } else {
        return result;
    }
}

fn parse_command_2(command: &str) -> Box<dyn Fn(usize) -> usize> {
    let commands_chars: Vec<char> = command.chars().collect();
    if command == "[oct]" {
        return Box::new(oct_2);
    } else if command == "[bksp]" {
        return Box::new(bksp);
    } else if commands_chars[1] == '*' {
        let num = commands_chars[2..commands_chars.len()-1].iter().collect::<String>().parse().unwrap();
        return multiply_num_2(num);
    } else if commands_chars[1] == '/' {
        let num = commands_chars[2..commands_chars.len()-1].iter().collect::<String>().parse().unwrap();
        return divide_num(num);
    } else if commands_chars[2] == '-' {
        let num1 = commands_chars[1].to_digit(10).unwrap() as usize;
        let num2 = commands_chars[4].to_digit(10).unwrap() as usize;
        return replace_num(num1, num2);
    } else {
        let num = commands_chars[1..commands_chars.len()-1].iter().collect::<String>().parse().unwrap();
        return enter_num_2(num);
    }
}

fn part2(input: &str) -> usize {
    let commands: Vec<_> = input
        .split(' ').
        map(parse_command_2).
        collect();

    // Triple loop over commands, generating and storing resulting numbers in a set
    let mut results = HashSet::from([0]);
    let mut queue = VecDeque::new();
    queue.push_back(0);
    while let Some(value) = queue.pop_front() {
        // Calculate outputs for each possible command, if unseen, add to queue
        for f in &commands {
            let result = f(value);
            if !results.contains(&result) {
                queue.push_back(result);
                results.insert(result);
            }
        }
    }
    return results.iter().sum();
}