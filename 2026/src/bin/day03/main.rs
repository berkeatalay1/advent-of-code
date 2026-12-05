use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).expect("Failed to read puzzle input from stdin");

    let area: Vec<Vec<&str>> = input.lines().map(|line| line.split("").filter(|cell| !cell.is_empty()).collect()).collect();

    let mut sq_counter = 0;

    for (y, row) in area.iter().enumerate() {
        for x in 0..row.len() {
            let remaining = (area.len() - 1 - y).min(row.len() - 1 - x);
            for size in 1..=remaining {
                if area[y][x] != "#" {
                    continue;
                }
                if area[y + size][x] != "#" {
                    continue;
                }
                if area[y][x + size] != "#" {
                    continue;
                }
                if area[y + size][x + size] != "#" {
                    continue;
                }

                sq_counter += 1
            }
            // Opposite corner: area[y + size][x + size]
        }
    }
    println!("Square count {sq_counter}");
    // TODO: Add the rotated squares to the Part 2 total.
    println!("Part 2: {sq_counter}");
}
