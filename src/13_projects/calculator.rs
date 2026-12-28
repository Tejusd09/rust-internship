use std::io::{self, Write};
use std::process;

#[derive(Clone, Copy)]
enum Operation {
    Add,
    Subtract,
    Multiply,
    Divide,
    Modulus,
}

impl Operation {
    fn from_choice(choice: &str) -> Option<Self> {
        match choice {
            "1" => Some(Operation::Add),
            "2" => Some(Operation::Subtract),
            "3" => Some(Operation::Multiply),
            "4" => Some(Operation::Divide),
            "5" => Some(Operation::Modulus),
            _ => None,
        }
    }

    fn symbol(self) -> char {
        match self {
            Operation::Add => '+',
            Operation::Subtract => '-',
            Operation::Multiply => '*',
            Operation::Divide => '/',
            Operation::Modulus => '%',
        }
    }
}

fn calculate(operation: Operation, left: f64, right: f64) -> Result<f64, &'static str> {
    let result = match operation {
        Operation::Add => left + right,
        Operation::Subtract => left - right,
        Operation::Multiply => left * right,
        Operation::Divide => {
            if right == 0.0 {
                return Err("Cannot divide by zero.");
            }
            left / right
        }
        Operation::Modulus => {
            if right == 0.0 {
                return Err("Cannot find the remainder when dividing by zero.");
            }
            left % right
        }
    };

    if result.is_finite() {
        Ok(result)
    } else {
        Err("The result is too large to display.")
    }
}

fn parse_number(text: &str) -> Option<f64> {
    match text.trim().parse::<f64>() {
        Ok(number) if number.is_finite() => Some(number),
        _ => None,
    }
}

fn read_line(prompt: &str) -> String {
    print!("{prompt}");
    let _ = io::stdout().flush();

    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(0) => {
            println!("\nNo more input. Goodbye!");
            process::exit(0);
        }
        Ok(_) => input.trim().to_string(),
        Err(_) => {
            println!("\nCould not read input. Goodbye!");
            process::exit(0);
        }
    }
}

fn read_number(prompt: &str) -> f64 {
    loop {
        let input = read_line(prompt);
        match parse_number(&input) {
            Some(number) => return number,
            None => println!("Please enter a valid number, such as 12 or 3.5."),
        }
    }
}

fn print_menu() {
    println!("\nCalculator");
    println!("1. Addition");
    println!("2. Subtraction");
    println!("3. Multiplication");
    println!("4. Division");
    println!("5. Modulus");
    println!("6. Exit");
}

fn run_operation(operation: Operation) {
    let left = read_number("Enter the first number: ");
    let right = read_number("Enter the second number: ");

    match calculate(operation, left, right) {
        Ok(result) => println!("{left} {} {right} = {result}", operation.symbol()),
        Err(message) => println!("{message}"),
    }
}

fn main() {
    loop {
        print_menu();
        let choice = read_line("Choose an option (1-6): ");

        if choice == "6" {
            println!("Goodbye!");
            break;
        }

        match Operation::from_choice(&choice) {
            Some(operation) => run_operation(operation),
            None => println!("Invalid choice. Please pick a number from 1 to 6."),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn basic_operations_return_expected_results() {
        assert_eq!(calculate(Operation::Add, 8.0, 2.0), Ok(10.0));
        assert_eq!(calculate(Operation::Subtract, 8.0, 2.0), Ok(6.0));
        assert_eq!(calculate(Operation::Multiply, 8.0, 2.0), Ok(16.0));
        assert_eq!(calculate(Operation::Divide, 8.0, 2.0), Ok(4.0));
        assert_eq!(calculate(Operation::Modulus, 9.0, 4.0), Ok(1.0));
    }

    #[test]
    fn division_and_modulus_by_zero_are_rejected() {
        assert!(calculate(Operation::Divide, 5.0, 0.0).is_err());
        assert!(calculate(Operation::Modulus, 5.0, 0.0).is_err());
    }

    #[test]
    fn parse_number_rejects_invalid_input() {
        assert_eq!(parse_number("-2.5"), Some(-2.5));
        assert_eq!(parse_number("abc"), None);
        assert_eq!(parse_number("inf"), None);
    }
}
