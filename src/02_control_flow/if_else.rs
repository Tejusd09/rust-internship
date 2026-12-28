fn describe_temperature(temperature: i32) -> &'static str {
    if temperature >= 30 {
        "hot"
    } else if temperature >= 20 {
        "warm"
    } else if temperature >= 10 {
        "cool"
    } else {
        "cold"
    }
}

fn main() {
    let items_in_cart = 3;

    if items_in_cart > 0 {
        println!("Your cart has {} items.", items_in_cart);
    }

    let is_member = false;

    if is_member {
        println!("Member discount applied.");
    } else {
        println!("Regular price applied.");
    }

    for temperature in [35, 24, 12, -2] {
        println!(
            "{} degrees is {}.",
            temperature,
            describe_temperature(temperature)
        );
    }
}
