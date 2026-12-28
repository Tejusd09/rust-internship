fn sum_of_digits(mut number: u32) -> u32 {
    let mut total = 0;
    while number > 0 {
        total += number % 10;
        number /= 10;
    }
    total
}

fn main() {
    for number in [1234, 999, 507, 0] {
        println!("Sum of digits of {} is {}.", number, sum_of_digits(number));
    }
}
