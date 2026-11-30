use std::io::{self, Read};

fn main() {
    const STARTING_NUMBER: i32 = 50;
    const MIN_NUMBER: i32 = 0;
    const MAX_NUMBER: i32 = 99;
    const DIAL_SIZE: i32 = MAX_NUMBER - MIN_NUMBER + 1;

    let mut total_zero_count = 0;
    let mut current_dial = STARTING_NUMBER;

    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("Failed to read puzzle input from stdin");
    let instructions: Vec<&str> = input.lines().collect();
    for instruction in instructions {
        let rotation = &instruction[0..1]; // get first character
        let number: i32 = instruction[1..].parse().unwrap(); // get the number after the first character
        let full_turns = number / DIAL_SIZE;
        let steps = number - full_turns * DIAL_SIZE;
        current_dial = match rotation {
            "L" => current_dial - steps,
            "R" => current_dial + steps,
            _ => panic!("Invalid rotation: {}", rotation),
        };

        if current_dial > MAX_NUMBER {
            current_dial -= DIAL_SIZE;
        } else if current_dial < MIN_NUMBER {
            current_dial += DIAL_SIZE;
        }
        if current_dial == 0 {
            total_zero_count += 1;
        }
    }
    println!("Total zero count: {}", total_zero_count);
}
