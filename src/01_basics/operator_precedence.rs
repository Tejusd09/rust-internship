fn main() {
    let default_order = 2 + 3 * 4;
    let grouped = (2 + 3) * 4;
    println!("2 + 3 * 4 = {default_order}");
    println!("(2 + 3) * 4 = {grouped}");

    let left_to_right = 20 - 5 - 3;
    println!("20 - 5 - 3 = {left_to_right}");

    let score = 70;
    let bonus = 10;
    let passed = score + bonus >= 75 && score > 50;
    println!("score + bonus >= 75 && score > 50 = {passed}");

    let mixed = true || false && false;
    println!("true || false && false = {mixed}");
}
