fn reverse_number(mut number: u32) -> u32 {
    let mut reversed = 0;
    while number > 0 {
        let digit = number % 10;
        reversed = reversed * 10 + digit;
        number /= 10;
    }
    reversed
}

fn main() {
    for number in [12345, 908, 1200, 7] {
        println!("{} reversed is {}.", number, reverse_number(number));
    }
}
