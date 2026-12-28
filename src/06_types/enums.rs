enum OrderStatus {
    Pending,
    Shipped(String),
    Delivered { received_by: String },
    Cancelled { reason: String },
}

enum PaymentMethod {
    Cash,
    Card { last_four_digits: String },
    Wallet { provider: String, balance: f64 },
}

fn describe_status(status: &OrderStatus) -> String {
    match status {
        OrderStatus::Pending => String::from("Waiting to be shipped"),
        OrderStatus::Shipped(tracking_code) => {
            format!("Shipped with tracking code {tracking_code}")
        }
        OrderStatus::Delivered { received_by } => format!("Delivered to {received_by}"),
        OrderStatus::Cancelled { reason } => format!("Cancelled because {reason}"),
    }
}

fn describe_payment(payment: &PaymentMethod) -> String {
    match payment {
        PaymentMethod::Cash => String::from("Cash on delivery"),
        PaymentMethod::Card { last_four_digits } => format!("Card ending in {last_four_digits}"),
        PaymentMethod::Wallet { provider, balance } => {
            format!("{provider} wallet with {balance:.2} available")
        }
    }
}

fn main() {
    let statuses = [
        OrderStatus::Pending,
        OrderStatus::Shipped(String::from("TRK-4821")),
        OrderStatus::Delivered {
            received_by: String::from("Meera"),
        },
        OrderStatus::Cancelled {
            reason: String::from("the item was out of stock"),
        },
    ];

    for status in &statuses {
        println!("Order status: {}", describe_status(status));
    }

    let payments = [
        PaymentMethod::Cash,
        PaymentMethod::Card {
            last_four_digits: String::from("4242"),
        },
        PaymentMethod::Wallet {
            provider: String::from("QuickPay"),
            balance: 750.0,
        },
    ];

    for payment in &payments {
        println!("Payment method: {}", describe_payment(payment));
    }
}
