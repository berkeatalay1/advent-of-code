use std::io::{self, Read};

fn main() {
    let mut program = String::new();
    io::stdin()
        .read_to_string(&mut program)
        .expect("Failed to read puzzle input from stdin");

    let route = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut distance = 0;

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
}
