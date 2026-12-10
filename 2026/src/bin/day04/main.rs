use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).expect("Failed to read puzzle input from stdin");

    let barcodes: Vec<&str> = input.lines().collect();
    let mut total = 0;

    for barcode in &barcodes {
        total += min_instructions(barcode);
    }
    println!("{total}");

    let combined = barcodes.concat();
    println!("Part 2: {}", min_instructions(&combined));
}

fn min_instructions(barcode: &str) -> usize {
    eprintln!("Current {barcode}");
    let barcs: Vec<&str> = barcode.split("").filter(|s| !s.is_empty()).collect();
    for instructions_length in 1..=barcs.len() {
        let mut is_possible = true;
        let mut initial = barcs[..instructions_length].to_vec();
        eprintln!("Checking for {instructions_length} with {}", initial.concat());

        for chunk in barcs[instructions_length..].chunks(instructions_length) {
            for (i, &color) in chunk.iter().enumerate() {
                if color == "?" {
                    continue;
                }
                if initial[i] == "?" {
                    initial[i] = color;
                } else if initial[i] != color {
                    is_possible = false;
                    break;
                }
            }
            if !is_possible {
                break;
            }
        }

        if is_possible {
            return instructions_length;
        }
    }
    0
}
