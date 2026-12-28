fn discount_percent_for(price: f64) -> f64 {
    if price >= 500.0 {
        20.0
    } else if price >= 200.0 {
        10.0
    } else if price >= 100.0 {
        5.0
    } else {
        0.0
    }
}

fn discount_amount(price: f64, discount_percent: f64) -> f64 {
    price * discount_percent / 100.0
}

fn final_price(price: f64, discount_percent: f64) -> f64 {
    price - discount_amount(price, discount_percent)
}

fn main() {
    for price in [50.0, 120.0, 250.0, 600.0] {
        let discount_percent = discount_percent_for(price);
        println!(
            "Price {}: {}% off saves {}, final price {}.",
            price,
            discount_percent,
            discount_amount(price, discount_percent),
            final_price(price, discount_percent)
        );
    }
}
