fn celsius_to_fahrenheit(celsius: f64) -> f64 {
    celsius * 9.0 / 5.0 + 32.0
}

fn fahrenheit_to_celsius(fahrenheit: f64) -> f64 {
    (fahrenheit - 32.0) * 5.0 / 9.0
}

fn main() {
    let celsius = 37.0;
    let fahrenheit = 98.6;

    println!("{celsius:.1} C = {:.1} F", celsius_to_fahrenheit(celsius));
    println!(
        "{fahrenheit:.1} F = {:.1} C",
        fahrenheit_to_celsius(fahrenheit)
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn converts_boiling_point() {
        assert_eq!(celsius_to_fahrenheit(100.0), 212.0);
        assert_eq!(fahrenheit_to_celsius(212.0), 100.0);
    }
}
