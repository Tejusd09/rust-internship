fn factorial(number: u64) -> u64 {
    let mut result = 1;
    for factor in 2..=number {
        result *= factor;
    }
    result
}

fn main() {
    for number in [0, 1, 5, 10] {
        println!("{}! = {}", number, factorial(number));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn computes_factorials() {
        assert_eq!(factorial(0), 1);
        assert_eq!(factorial(5), 120);
    }
}
