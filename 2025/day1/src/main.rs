use std::fs;
use std::io;

fn read_input(test_mode: bool) -> io::Result<Vec<(char, i32)>> {
    let filename = if test_mode { "input_test.txt" } else { "input.txt" };
    let contents = fs::read_to_string(filename)?;
    let result: Vec<(char, i32)> = contents
        .lines()
        .filter_map(|line| {
            let line = line.trim();
            if line.is_empty() {
                return None;
            }
            let direction = line.chars().next()?;
            let value = line[1..].parse::<i32>().ok()?;
            Some((direction, value))
        })
        .collect();
    Ok(result)
}

fn solution1(test_mode: bool) -> i32 {
    let mut times_at_zero = 0;
    
    match read_input(test_mode) {
        Ok(data) => {
            let mut dial = 50;
            for (direction, value) in data {
                let value: i32 = value % 100;
                let clicks: i32 = if direction == 'L' { value * -1 } else { value };
                dial = (dial + clicks).rem_euclid(100);
                if dial == 0 {
                    times_at_zero += 1;
                }
            }
        }
        Err(e) => {
            eprintln!("Error reading file: {}", e);
        }
    }
    times_at_zero
}

fn solution2(test_mode: bool) -> i32 {
    let mut cnt_zero = 0;
    match read_input(test_mode) {
        Ok(data) => {
            let mut dial = 50;
            for (direction, value) in data {
                let (rotations, value) = (value / 100, value % 100);
                let clicks = if direction == 'L' { value * -1 } else { value };
                let next_p = dial + clicks;
                cnt_zero += rotations;
                if dial != 0 {  
                    if (next_p <= 0 && direction == 'L') || (next_p >= 100 && direction == 'R') {
                        cnt_zero += 1;
                    }
                }
                dial = next_p.rem_euclid(100);
            }
        }
        Err(e) => {
            eprintln!("Error reading file: {}", e);
        }
    }
    cnt_zero
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let test_mode = args.iter().any(|arg| arg == "-t" || arg == "--test");
    
    println!("Password is: {}", solution1(test_mode));
    println!("Password is: {}", solution2(test_mode));
}


