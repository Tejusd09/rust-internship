use std::io::{self, Write};

fn read_number(prompt: &str) -> Option<f64> {
    print!("{prompt}");
    io::stdout().flush().expect("Could not display the prompt");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Could not read input");

    match input.trim().parse::<f64>() {
        Ok(value) if value > 0.0 => Some(value),
        _ => None,
    }
}

fn main() {
    let Some(amount) = read_number("Enter amount in USD: ") else {
        println!("Please enter a positive amount.");
        return;
    };
    let Some(exchange_rate) = read_number("Enter exchange rate (INR per USD): ") else {
        println!("Please enter a positive exchange rate.");
        return;
    };

    let converted_amount = amount * exchange_rate;
    println!("{amount:.2} USD = {converted_amount:.2} INR");
}
