fn main() {
    let quantity = 5;
    println!("Original quantity: {quantity}");

    let quantity = quantity * 2;
    println!("Doubled quantity: {quantity}");

    let input = "42";
    let input: i32 = input.parse().expect("Sample input is a number");
    println!("Parsed input plus 8: {}", input + 8);
}
