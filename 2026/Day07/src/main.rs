use std::collections::HashMap;
use std::env;
use std::fs;
use good_lp::{
    constraint, default_solver, variable, Constraint, ProblemVariables, Solution,
    SolverModel, Variable,
};

fn main() {
    let filename = env::args()
        .nth(1)
        .unwrap_or_else(|| "input.txt".to_string());

    let input = fs::read_to_string(&filename)
        .expect("Failed to read file");

    println!("Part 1: {:?}", part1(&input));
    println!("Part 2: {:?}", part2(&input));
}

fn resolve(loc: String, locations: &HashMap<String, Vec<&str>>, coords: &mut HashMap<String, (i32, i32)>) -> (i32, i32) {
    // Recursive fn, searches up loc, parses the evaluation, recursively obtain coordinates
    if !coords.contains_key(&loc) {
        let eval = &locations[&loc];
        if eval[1] == "at" {
            let string_coords = eval[2];
            let parsed_coords: Vec<i32> = string_coords
                .split(",")
                .map(|x| x.to_string().parse().unwrap())
                .collect();
            coords.insert(loc.clone(), (parsed_coords[0], parsed_coords[1]));
        } else if eval[1] == "between" {
            let coord1 = resolve(eval[2].to_string(), locations, coords);
            let coord2 = resolve(eval[4].to_string(), locations, coords);
            coords.insert(loc.clone(), ((coord1.0 + coord2.0)/2, (coord1.1 + coord2.1)/2));
        } else {
            let ref_coord = resolve(eval[3].to_string(), locations, coords);
            let differential: Vec<i32> = eval[1].split(",").map(|x| x.to_string().parse().unwrap()).collect();
            coords.insert(loc.clone(), (ref_coord.0 + differential[0], ref_coord.1 + differential[1]));
        }
    }
    return coords[&loc];
}

fn part1(input: &str) -> (i32, i32) {
    let mut locations: HashMap<String, Vec<&str>> = HashMap::new();
    let mut coords: HashMap<String, (i32, i32)> = HashMap::new();
    for line in input.lines() {
        let split: Vec<_> = line.split(" ").collect();
        locations.insert(split[0].to_string(), split[1..].to_vec());
    }
    return resolve("SHOVEL".to_string(), &locations, &mut coords);
}

fn part2(input: &str) -> (i32, i32) {
    let mut vars = ProblemVariables::new();
    let mut var_map: HashMap<String, Variable> = HashMap::new();
    let mut constraints: Vec<Constraint> = Vec::new();

    // Create all variables and constraints
    for line in input.lines() {
        let statement: Vec<_> = line.split(" ").map(|x| x.to_string()).collect();
        for suffix in ["_x", "_y"] {
            // Add in main location as variable
            let name1 = statement[0].clone();
            let var1 = format!("{name1}{suffix}");
            let v1 = *var_map
                .entry(var1)
                .or_insert_with(|| vars.add(variable()));
        
            // Parse for different instruction type
            if statement[2] == "at" {
                let string_coords = statement[3].clone();
                let parsed_coords: Vec<i32> = string_coords
                    .split(",")
                    .map(|x| x.to_string().parse().unwrap())
                    .collect();
                if suffix == "_x" {
                    constraints.push(constraint!(v1 == parsed_coords[0]));
                } else {
                    constraints.push(constraint!(v1 == parsed_coords[1]));
                }
            } else if statement[2] == "between" {
                let name2 = statement[3].clone();
                let var2 = format!("{name2}{suffix}");
                let v2 = *var_map
                    .entry(var2)
                    .or_insert_with(|| vars.add(variable()));

                let name3 = statement[5].clone();
                let var3 = format!("{name3}{suffix}");
                let v3 = *var_map
                    .entry(var3)
                    .or_insert_with(|| vars.add(variable()));
                constraints.push(constraint!(2*v1 == v2 + v3));
            } else {
                let differential: Vec<i32> = statement[2].split(",").map(|x| x.to_string().parse().unwrap()).collect();
                let name2 = statement[4].clone();
                let var2 = format!("{name2}{suffix}");
                let v2 = *var_map
                    .entry(var2)
                    .or_insert_with(|| vars.add(variable()));
                if suffix == "_x" {
                    constraints.push(constraint!(v1 == v2 + differential[0]));
                } else {
                    constraints.push(constraint!(v1 == v2 + differential[1]));
                }
            }
        }
    }

    // Solve system
    let solution = vars
        .minimise(0)
        .using(default_solver)
        .with_all(constraints)
        .solve()
        .unwrap();

    let x = solution.value(var_map["X_x"]).round() as i32;
    let y = solution.value(var_map["X_y"]).round() as i32;
    return (x, y);
}
