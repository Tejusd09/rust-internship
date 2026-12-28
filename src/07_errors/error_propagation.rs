use std::fmt;
use std::num::ParseIntError;

enum OrderError {
    InvalidNumber(ParseIntError),
    EmptyOrder,
    OverBudget { total: u32, budget: u32 },
}

impl fmt::Display for OrderError {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match self {
            OrderError::InvalidNumber(error) => write!(formatter, "invalid number: {error}"),
            OrderError::EmptyOrder => write!(formatter, "quantity must be at least 1"),
            OrderError::OverBudget { total, budget } => {
                write!(formatter, "total {total} is over the budget of {budget}")
            }
        }
    }
}

impl From<ParseIntError> for OrderError {
    fn from(error: ParseIntError) -> Self {
        OrderError::InvalidNumber(error)
    }
}

fn parse_number(input: &str) -> Result<u32, OrderError> {
    let number = input.trim().parse::<u32>()?;
    Ok(number)
}

fn calculate_total(price_input: &str, quantity_input: &str) -> Result<u32, OrderError> {
    let price = parse_number(price_input)?;
    let quantity = parse_number(quantity_input)?;

    if quantity == 0 {
        return Err(OrderError::EmptyOrder);
    }

    Ok(price.saturating_mul(quantity))
}

fn place_order(price_input: &str, quantity_input: &str, budget: u32) -> Result<String, OrderError> {
    let total = calculate_total(price_input, quantity_input)?;

    if total > budget {
        return Err(OrderError::OverBudget { total, budget });
    }

    Ok(format!("Order placed for {total}"))
}

fn main() {
    let orders = [("50", "3"), ("fifty", "2"), ("20", "0"), ("400", "5")];

    for (price, quantity) in orders {
        match place_order(price, quantity, 1000) {
            Ok(confirmation) => println!("{confirmation}"),
            Err(error) => println!("Order ({price}, {quantity}) failed: {error}"),
        }
    }
}
