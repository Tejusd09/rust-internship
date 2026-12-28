use std::fmt;

enum WithdrawalError {
    InvalidAmount,
    InsufficientFunds { requested: u32, available: u32 },
    LimitExceeded(u32),
}

impl fmt::Display for WithdrawalError {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match self {
            WithdrawalError::InvalidAmount => {
                write!(formatter, "withdrawal amount must be greater than zero")
            }
            WithdrawalError::InsufficientFunds {
                requested,
                available,
            } => write!(
                formatter,
                "requested {requested}, but only {available} is available"
            ),
            WithdrawalError::LimitExceeded(limit) => {
                write!(formatter, "withdrawal exceeds the limit of {limit}")
            }
        }
    }
}

const WITHDRAWAL_LIMIT: u32 = 1000;

fn withdraw(balance: u32, amount: u32) -> Result<u32, WithdrawalError> {
    if amount == 0 {
        Err(WithdrawalError::InvalidAmount)
    } else if amount > WITHDRAWAL_LIMIT {
        Err(WithdrawalError::LimitExceeded(WITHDRAWAL_LIMIT))
    } else if amount > balance {
        Err(WithdrawalError::InsufficientFunds {
            requested: amount,
            available: balance,
        })
    } else {
        Ok(balance - amount)
    }
}

fn main() {
    let balance = 500;

    for amount in [200, 0, 800, 1500] {
        match withdraw(balance, amount) {
            Ok(remaining) => println!("Withdrew {amount}. Remaining balance: {remaining}"),
            Err(error) => {
                println!("Could not withdraw {amount}: {error}");

                if let WithdrawalError::InsufficientFunds {
                    requested,
                    available,
                } = error
                {
                    println!("  You need {} more.", requested - available);
                }
            }
        }
    }
}

#[cfg(test)]
#[test]
fn withdraw_reports_each_failure() {
    assert!(matches!(withdraw(500, 200), Ok(300)));
    assert!(matches!(
        withdraw(500, 0),
        Err(WithdrawalError::InvalidAmount)
    ));
    assert!(matches!(
        withdraw(500, 800),
        Err(WithdrawalError::InsufficientFunds { .. })
    ));
    assert!(matches!(
        withdraw(500, 1500),
        Err(WithdrawalError::LimitExceeded(WITHDRAWAL_LIMIT))
    ));
}

#[cfg(test)]
#[test]
fn error_message_is_readable() {
    assert_eq!(
        WithdrawalError::InvalidAmount.to_string(),
        "withdrawal amount must be greater than zero"
    );
}
