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

fn move_left(cur_position: i32, value: i32, test_mode: bool) -> i32 {
    let (hundreds, steps) = (value / 100, value % 100);
    
    let mut new_position = cur_position;

    if test_mode {
        println!("\tMoving left: hundreds: {}, steps: {}, cur_position: {}", hundreds, steps, cur_position);
    }
    if steps <= cur_position {
        if test_mode {
            print!("\tSimple move left\n");
        }
        new_position -= steps;
    }
    else {
        if test_mode {
            print!("\tWrap around move left\n");
        }
        new_position = 100 + cur_position - steps;
    }
    if hundreds > 0 && hundreds % 2 == 0 {
        if test_mode {
            print!("\tOdd hundreds, flipping position\n");
        }
        new_position = 100 - new_position;
    }
    if test_mode {
        println!("\tNew position: {}", new_position);
    }
    // else if hundreds % 2 == 1 {
    //     new_position = 100 - steps - cur_position;
    // } else {
    //     new_position = steps - 100 - cur_position;
    // }
    new_position
}

fn move_right(cur_position: i32, value: i32) -> i32 {
    let (_, remainder) = (value / 100, value % 100);
    let mut new_position = cur_position + remainder;
    if new_position >= 100 {
        new_position = new_position - 100;
    }
    new_position
}

fn part_1(test_mode: bool, debug: bool) -> i32 {
    let mut times_at_zero = 0;
    
    match read_input(test_mode) {
        Ok(data) => {
            let mut cur_position = 50;
            for (direction, value) in data {
                let mut value = value;
                if debug {
                    println!("Processing instruction: Direction: {}, Value: {}", direction, value);
                }
                if direction == 'L' {
                    value *= -1;
                }
                cur_position = (cur_position + value).rem_euclid(100);               

                    //     if direction == 'L' {
                //     cur_position = cur_position  move_left(cur_position, value, test_mode);
                // } else {
                //     cur_position = move_right(cur_position, value);
                // }
                if cur_position == 0 {
                    times_at_zero += 1;
                }
                if debug {
                    println!("New Position: {}", cur_position);
                }
            }
        }
        Err(e) => {
            eprintln!("Error reading file: {}", e);
        }
    }
    times_at_zero
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let test_mode = args.iter().any(|arg| arg == "-t" || arg == "--test");
    let debug = args.iter().any(|arg| arg == "-d" || arg == "--debug");
    
    let password = part_1(test_mode, debug);
    println!("Password is: {}", password);
}


