fn is_prime(number: u32) -> bool {
    if number < 2 {
        return false;
    }

    let mut divisor = 2;

    while divisor * divisor <= number {
        if number % divisor == 0 {
            return false;
        }
        divisor += 1;
    }

    true
}

fn main() {
    for number in [1, 2, 17, 21, 29] {
        if is_prime(number) {
            println!("{} is prime.", number);
        } else {
            println!("{} is not prime.", number);
        }
    }

    print!("Primes up to 30:");
    for number in 2..=30 {
        if is_prime(number) {
            print!(" {}", number);
        }
    }
    println!();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifies_primes() {
        assert!(is_prime(2));
        assert!(is_prime(29));
    }

    #[test]
    fn rejects_non_primes() {
        assert!(!is_prime(1));
        assert!(!is_prime(21));
    }
}
