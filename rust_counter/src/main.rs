use std::io;

struct Counter {
    value: i32,
}

impl Counter {
    fn new() -> Self {
        Counter { value: 0 }
    }

    fn increment(&mut self) {
        self.value += 1;
    }

    fn decrement(&mut self) {
        self.value -= 1;
    }

    fn reset(&mut self) {
        self.value = 0;
    }

    fn get_value(&self) -> i32 {
        self.value
    }
}

fn main() {
    let mut counter = Counter::new();
    
    loop {
        println!("\nCounter Value: {}", counter.get_value());
        println!("1. Increment");
        println!("2. Decrement");
        println!("3. Reset");
        println!("4. Exit");
        println!("Choose an option: ");

        let mut choice = String::new();
        io::stdin()
            .read_line(&mut choice)
            .expect("Failed to read line");

        match choice.trim() {
            "1" => {
                counter.increment();
                println!("Incremented!");
            }
            "2" => {
                counter.decrement();
                println!("Decremented!");
            }
            "3" => {
                counter.reset();
                println!("Reset!");
            }
            "4" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid option"),
        }
    }
}