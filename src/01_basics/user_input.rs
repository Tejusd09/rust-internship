use std::io::{self, Write};

fn read_input(prompt: &str) -> String {
    print!("{prompt}");
    io::stdout().flush().expect("Could not display the prompt");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Could not read input");
    input.trim().to_string()
}

fn main() {
    let name = read_input("Enter your name: ");
    let age_text = read_input("Enter your age: ");

    match age_text.parse::<u32>() {
        Ok(age) => println!("Hello, {name}! You are {age} years old."),
        Err(_) => println!("Hello, {name}! Please enter age as a whole number."),
    }
}
