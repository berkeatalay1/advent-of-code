use std::cmp::Reverse;
use std::collections::BTreeMap;
use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("Failed to read puzzle input from stdin");
    let mut counts = BTreeMap::new();
    for line in input.lines() {
        let id = line.trim().parse::<i64>().expect("Expected a numeric ID");
        *counts.entry(id).or_insert(0usize) += 1;
    }

    let mut entries: Vec<_> = counts.into_iter().collect();
    entries.sort_by_key(|&(_, count)| count);

    let mut counter = 0;
    let mut total = 1;
    for (id, count) in &entries {
        println!("{id}: {count}");
        total *= id ;
        counter += 1 ;
        if counter == 3 {
            break;
        }
    }
    println!("Total {total}");
    entries.sort_by_key(|&(_, count)| Reverse(count));
    let mut counter = 0;
    let mut total = 1;
    for (id, count) in entries {
        println!("{id}: {count}");
        total *= id ;
        counter += 1 ;
        if counter == 3 {
            break;
        }
    }
    println!("Total {total}");
}
