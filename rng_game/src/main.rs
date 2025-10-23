use std::io;
use std::time::{SystemTime, UNIX_EPOCH};

fn simple_random(max: u32) -> u32 {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    (nanos % max as u128) as u32 + 1
}

fn main() {
    println!("Guess the number!");

    let secret_number = simple_random(100);
    let mut attempts = 0;

    loop {
        println!("Please input your guess (1-100):");

        let mut guess = String::new();

        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => {
                println!("Please enter a valid number!");
                continue;
            }
        };

        attempts += 1;

        if guess < secret_number {
            println!("Too small!");
        } else if guess > secret_number {
            println!("Too big!");
        } else {
            println!("You win! Found it in {} attempts!", attempts);
            break;
        }
    }
}