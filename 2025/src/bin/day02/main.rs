use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("Failed to read puzzle input from stdin");

    println!("Read {} input lines.", input.lines().count());
    let mut total = 0;
    for range in input.trim().split(',') {
        let (start, end) = range.split_once('-').expect("expected start-end");
        println!("{start} to {end}");

        let start = start.trim().parse::<u64>().expect("invalid range start");
        let end = end.trim().parse::<u64>().expect("invalid range end");

        for id in start..=end {
            let id_text = id.to_string();
            let current_len = id_text.len();
            for check_len in 1..=current_len / 2 {
                // if check_len * 2 != current_len {
                //     continue;
                // }
                //Returned to original version for the second part of the questions
                if current_len % check_len != 0 {
                    //println!("Can't divide equal parts, {id}, {current_len}, {check_len}");
                    continue;
                }
                let check_count = (current_len / check_len) - 1;
                let current_control = chunk_at(&id_text, check_len, 0);
                let mut is_found = true;
                for i in 0..check_count {
                    let current_check = chunk_at(&id_text, check_len, i + 1);
                    if current_check != current_control {
                        is_found = false;
                        break;
                    }
                }
                if is_found {
                    println!("added {id}");
                    total += id;
                    break;
                }
            }
        }
    }
    println!("total is {total}");
}

fn chunk_at(id_text: &str, check_len: usize, index: usize) -> &str {
    let start = check_len * index;
    &id_text[start..start + check_len]
}

#[cfg(test)]
mod tests {
    use super::chunk_at;

    #[test]
    fn slices_chunks_at_the_requested_width() {
        assert_eq!(chunk_at("123456", 2, 0), "12");
        assert_eq!(chunk_at("123456", 2, 1), "34");
        assert_eq!(chunk_at("123456", 2, 2), "56");
        assert_eq!(chunk_at("123456", 3, 1), "456");
    }
}
