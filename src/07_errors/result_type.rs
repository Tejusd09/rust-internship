fn safe_divide(numerator: i32, denominator: i32) -> Result<i32, String> {
    if denominator == 0 {
        Err(String::from("cannot divide by zero"))
    } else {
        Ok(numerator / denominator)
    }
}

fn parse_quantity(input: &str) -> Result<u32, String> {
    input
        .trim()
        .parse::<u32>()
        .map_err(|error| format!("'{input}' is not a valid quantity ({error})"))
}

fn main() {
    for (numerator, denominator) in [(20, 4), (9, 0), (15, 3)] {
        match safe_divide(numerator, denominator) {
            Ok(quotient) => println!("{numerator} / {denominator} = {quotient}"),
            Err(message) => println!("{numerator} / {denominator} failed: {message}"),
        }
    }

    for input in ["42", " 7 ", "twelve", "-3"] {
        match parse_quantity(input) {
            Ok(quantity) => println!("Parsed quantity: {quantity}"),
            Err(message) => println!("Parse error: {message}"),
        }
    }

    let retries = "three".parse::<u8>().unwrap_or(3);
    println!("Retries: {retries}");
}

#[cfg(test)]
#[test]
fn safe_divide_handles_zero() {
    assert_eq!(safe_divide(10, 2), Ok(5));
    assert!(safe_divide(10, 0).is_err());
}

#[cfg(test)]
#[test]
fn parse_quantity_accepts_only_numbers() {
    assert_eq!(parse_quantity("15"), Ok(15));
    assert!(parse_quantity("abc").is_err());
}
