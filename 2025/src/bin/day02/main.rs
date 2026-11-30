use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("Failed to read puzzle input from stdin");

    println!("Read {} input lines.", input.lines().count());

    for range in input.trim().split(',') {
        let (start, end) = range.split_once('-').expect("expected start-end");
        println!("{start} to {end}");

        let start = start.trim().parse::<u64>().expect("invalid range start");
        let end = end.trim().parse::<u64>().expect("invalid range end");

        for id in start..=end {
            println!("Checking : {id}");
            let id_text = id.to_string();
            let current_len = id_text.len();
            for check_len in 1..=current_len / 2 {
                if current_len % check_len != 0 {
                    println!("Can't divide equal parts, {id}, {current_len}, {check_len}");
                    continue;
                }

                let check_count = (current_len / check_len) - 1;
                let current_control = &id_text[..check_len];
                println!("{current_control}"); // TODO remove this
                for i in 0..check_count {
                    let chunk_start = check_len * (i + 1);
                    let current_check = &id_text[chunk_start..chunk_start + check_len];
                    println!("Checking current_control({current_control}) with {current_check}");
                }
            }
        }
    }
}
