fn triple(number: i32) -> i32 {
    number * 3
}

fn pass_status(score: u32) -> &'static str {
    if score >= 50 { "pass" } else { "fail" }
}

fn main() {
    let base_price = 100;
    let tax = 18;

    let total_price = {
        let discount = 10;
        base_price + tax - discount
    };
    println!("Total price: {}", total_price);

    let price_band = match total_price {
        0..=50 => "low",
        51..=150 => "medium",
        _ => "high",
    };
    println!("Price band: {}", price_band);

    println!("Triple of 7: {}", triple(7));
    println!("Score 72: {}", pass_status(72));
    println!("Score 40: {}", pass_status(40));
}
