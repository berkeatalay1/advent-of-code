use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("Failed to read puzzle input from stdin");

    println!("Read {} input lines.", input.lines().count());
    let total_voltage = part1(&input);
    
    println!("Total Voltage fort part 1 is {total_voltage}");
    let total_voltage_2 = part2(&input);
    println!("Total Voltage fort part 2 is {total_voltage_2}");


}

fn part1(input: &str) -> i64 {
    let banks: Vec<&str> = input.lines().collect();
    let mut total_voltage = 0;
    for bank in banks {
        total_voltage += bank_voltage_with_battery_count(bank, 2);
    }
    total_voltage
}

fn part2(input: &str) -> i64 {
    let banks: Vec<&str> = input.lines().collect();
    let mut total_voltage = 0;
    for bank in banks {
        total_voltage += bank_voltage_with_battery_count(bank, 12);
    }
    total_voltage
}

//Replaces by oher
fn _bank_voltage(bank: &str) -> i32 {
    let mut max = -1;
    let mut max_index = 0;
    let mut batteries = bank.chars();
    let _ = batteries.next_back();
    for (i, battery) in batteries.enumerate() {
        let voltage: i32 = battery.to_string().parse().unwrap();
        if voltage > max {
            max = voltage;
            max_index = i;
        }
    }

    let mut second_max = -1;
    for battery in bank.chars().skip(max_index + 1) {
        let voltage: i32 = battery.to_string().parse().unwrap();
        if voltage > second_max {
            second_max = voltage;
        }
    }
    (max * 10) + second_max
}

fn bank_voltage_with_battery_count(bank: &str, count: usize) -> i64 {
    let mut selected: Vec<(i32, usize)> = vec![];
    let batteries: Vec<String> = bank.chars().map(|x| x.to_string()).collect();
    let mut remaining = count;
    let mut start = 0;

    while remaining > 0 {
        let last_allowed = batteries.len() - remaining;
        let candidates = &batteries[start..=last_allowed];

        let mut current_max: i32 = 0;
        let mut current_max_index = 0;
        for (i, battery) in candidates.iter().enumerate() {
            let voltage: i32 = battery.to_string().parse().unwrap();
            if voltage > current_max {
                current_max = voltage;
                current_max_index = i;
            }
        }
        selected.push((current_max, current_max_index));
        start += current_max_index + 1;

        remaining -= 1;
    }
    let selected_str = selected.iter().map(|x| x.0.to_string());
    let mut result_str = String::new();
    for item in selected_str {
        result_str = (result_str + &item).to_string();
    }
    return result_str.parse::<i64>().unwrap();
}

#[cfg(test)]
mod tests {
    use super::bank_voltage_with_battery_count;

    #[test]
    fn matches_the_twelve_battery_sample() {
        let sample_banks = [
            ("987654321111111", 987_654_321_111),
            ("811111111111119", 811_111_111_119),
            ("234234234234278", 434_234_234_278),
            ("818181911112111", 888_911_112_111),
        ];

        let mut total = 0;
        for (bank, expected) in sample_banks {
            let joltage = bank_voltage_with_battery_count(bank, 12);
            assert_eq!(joltage, expected, "bank {bank}");
            total += joltage;
        }

        assert_eq!(total, 3_121_910_778_619);
    }
}
