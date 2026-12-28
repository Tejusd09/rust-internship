fn ticket_category(age: u32) -> &'static str {
    match age {
        0..=12 => "child",
        13..=17 => "teen",
        18..=59 => "adult",
        _ => "senior",
    }
}

fn traffic_action(color: &str) -> &'static str {
    match color {
        "green" => "go",

        "yellow" | "amber" => "slow down",
        "red" => "stop",
        _ => "unknown signal",
    }
}

fn shipping_cost(order_total: u32, is_member: bool) -> u32 {
    match order_total {
        total if is_member && total >= 20 => 0,
        total if total >= 50 => 0,
        0..=19 => 8,
        _ => 5,
    }
}

fn main() {
    for age in [8, 15, 30, 70] {
        println!("Age {}: {} ticket", age, ticket_category(age));
    }

    for color in ["green", "amber", "red", "blue"] {
        println!("{} light: {}", color, traffic_action(color));
    }

    for (order_total, is_member) in [(25, true), (25, false), (10, false), (60, false)] {
        println!(
            "Order {} (member: {}): shipping costs {}",
            order_total,
            is_member,
            shipping_cost(order_total, is_member)
        );
    }
}
