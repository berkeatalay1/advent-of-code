use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).expect("Failed to read puzzle input from stdin");

    let area: Vec<Vec<&str>> = input.lines().map(|line| line.split("").filter(|cell| !cell.is_empty()).collect()).collect();

    let mut sq_counter = 0;
    let mut rt_sq_counter = 0;

    for (y, row) in area.iter().enumerate() {
        for x in 0..row.len() {
            let remaining = (area.len() - 1 - y).min(row.len() - 1 - x);
            for size in 1..=remaining {
                for offset in 0..size {
                    let top = area[y][x + offset];
                    if top != "#" {
                        continue;
                    }
                    let right = area[y + offset][x + size];
                    if right != "#" {
                        continue;
                    }
                    let bottom = area[y + size][x + size - offset];
                    if bottom != "#" {
                        continue;
                    }
                    let left = area[y + size - offset][x];
                    if left != "#" {
                        continue;
                    }
                    if offset == 0 {
                        sq_counter += 1;
                    }
                    rt_sq_counter += 1;
                }
            }
            // Opposite corner: area[y + size][x + size]
        }
    }
    println!("Square count {sq_counter}");
    println!("Part 2: {rt_sq_counter}");
}
