fn main() {
    let mut stock = 100;
    println!("Initial stock: {stock}");

    stock += 50;
    println!("After += 50: {stock}");

    stock -= 30;
    println!("After -= 30: {stock}");

    stock *= 2;
    println!("After *= 2: {stock}");

    stock /= 4;
    println!("After /= 4: {stock}");

    stock %= 7;
    println!("After %= 7: {stock}");
}
