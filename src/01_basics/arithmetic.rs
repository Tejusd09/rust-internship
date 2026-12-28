fn main() {
    let first = 20;
    let second = 6;

    println!("First number: {first}");
    println!("Second number: {second}");
    println!("Addition: {}", first + second);
    println!("Subtraction: {}", first - second);
    println!("Multiplication: {}", first * second);
    println!("Integer division: {}", first / second);
    println!("Remainder: {}", first % second);
    println!(
        "Decimal division: {:.2}",
        f64::from(first) / f64::from(second)
    );
}
