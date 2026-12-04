use std::collections::HashMap;
use std::io::{self, Read};

fn main() {
    let mut program = String::new();
    io::stdin()
        .read_to_string(&mut program)
        .expect("Failed to read puzzle input from stdin");

    let route = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut distance = 0;

    // Part 1 Calculations
    for next in program.chars() {
        if next.is_whitespace() {
            continue;
        }

        for steps in 1..=route.len() {
            let position = (distance + steps) % route.len();
            if route[position] == next {
                distance += steps;
                break;
            }
        }
    }
    println!("{distance}");
    let new_program = program_the_program(program);
    distance = 0;

    for next in new_program.chars() {
        if next.is_whitespace() {
            continue;
        }

        for steps in 1..=route.len() {
            let position = (distance + steps) % route.len();
            if route[position] == next {
                distance += steps;
                break;
            }
        }
    }
        println!("{distance}");

    // Part2 Calculations
}

fn program_the_program(program: String) -> String {
    let mut counts: HashMap<char, usize> = HashMap::new();
    for waypoint in program.chars() {
        if waypoint.is_whitespace() {
            continue;
        }
        *counts.entry(waypoint).or_insert(0) += 1;
    }
    
    let mut new_program = String::new();
    let order = ['r', 'v', 'b', 'g', 'y', 'o'];
    for waypoint in order {
        let count = counts.get(&waypoint).copied().unwrap_or(0);
        new_program.extend(std::iter::repeat_n(waypoint, count));
    }
    new_program
}
