use std::io::{self, Read};

fn main() {
    let mut input = String::new();
    io::stdin()
        .read_to_string(&mut input)
        .expect("Failed to read puzzle input from stdin");

    println!("Read {} input lines.", input.lines().count());
    let total_voltage = part1(&input);
    println!("Total Voltage is {total_voltage}");
}

fn part1(input: &str) -> i32 {
    let banks: Vec<&str> = input.lines().collect();
    let mut total_voltage = 0;
    for bank in banks {
        total_voltage += bank_voltage(bank);
    }
    total_voltage
}

fn bank_voltage(bank: &str) -> i32 {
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
