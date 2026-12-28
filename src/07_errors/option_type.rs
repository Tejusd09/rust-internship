fn find_price(item: &str) -> Option<u32> {
    match item {
        "coffee" => Some(120),
        "tea" => Some(60),
        "sandwich" => Some(150),
        _ => None,
    }
}

fn find_nickname(username: &str) -> Option<String> {
    if username == "alexandra" {
        Some(String::from("Alex"))
    } else {
        None
    }
}

fn main() {
    for item in ["coffee", "juice"] {
        match find_price(item) {
            Some(price) => println!("{item} costs {price}"),
            None => println!("{item} is not on the menu"),
        }
    }

    let tea_price = find_price("tea").unwrap_or(0);
    let juice_price = find_price("juice").unwrap_or(0);
    println!("Tea price: {tea_price}");
    println!("Juice price with fallback: {juice_price}");

    let doubled_price = find_price("sandwich").map(|price| price * 2);
    let missing_price = find_price("pizza").map(|price| price * 2);
    println!("Two sandwiches: {}", doubled_price.unwrap_or(0));
    println!("Two pizzas: {}", missing_price.unwrap_or(0));

    for username in ["alexandra", "vikram"] {
        let greeting = find_nickname(username)
            .map(|nickname| format!("Hello, {nickname}!"))
            .unwrap_or(format!("Hello, {username}!"));
        println!("{greeting}");
    }

    let scores = [70, 85, 90];
    match scores.get(5) {
        Some(score) => println!("Score at index 5: {score}"),
        None => println!("There is no score at index 5"),
    }
}
