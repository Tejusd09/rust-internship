fn classify(number: i32) -> &'static str {
    if number % 2 == 0 { "even" } else { "odd" }
}

fn main() {
    for number in [0, 7, 12, 25, -3] {
        println!("{} is {}.", number, classify(number));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifies_even_numbers() {
        assert_eq!(classify(8), "even");
    }

    #[test]
    fn identifies_odd_numbers() {
        assert_eq!(classify(-3), "odd");
    }
}
