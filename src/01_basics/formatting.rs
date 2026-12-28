fn main() {
    let product = "Keyboard";
    let price = 1299.5;
    let quantity = 3;

    println!("Product: {product}");
    println!("Price: {price:.2}");
    println!("Total: {:.2}", price * f64::from(quantity));
    println!("Order ID: {:05}", 42);

    println!("{:<12}{:>8}{:>12}", "Item", "Qty", "Price");
    println!("{product:<12}{quantity:>8}{price:>12.2}");

    let summary = format!("{quantity} x {product}");
    println!("Summary: {summary}");
}
