fn print_table(number: u32, limit: u32) {
    println!("Table of {}:", number);

    for multiplier in 1..=limit {
        println!("{} x {} = {}", number, multiplier, number * multiplier);
    }
}

fn main() {
    print_table(7, 10);
    print_table(12, 5);
}
