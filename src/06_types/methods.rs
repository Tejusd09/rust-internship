struct BankAccount {
    owner: String,
    balance: f64,
}

impl BankAccount {
    fn new(owner: &str, opening_balance: f64) -> Self {
        Self {
            owner: String::from(owner),
            balance: opening_balance,
        }
    }

    fn empty(owner: &str) -> Self {
        Self::new(owner, 0.0)
    }

    fn summary(&self) -> String {
        format!("{} has a balance of {:.2}", self.owner, self.balance)
    }

    fn can_afford(&self, amount: f64) -> bool {
        self.balance >= amount
    }

    fn deposit(&mut self, amount: f64) -> bool {
        if amount <= 0.0 {
            return false;
        }
        self.balance += amount;
        true
    }

    fn withdraw(&mut self, amount: f64) -> bool {
        if amount <= 0.0 || !self.can_afford(amount) {
            return false;
        }
        self.balance -= amount;
        true
    }

    fn close(self) -> f64 {
        println!("Closing the account of {}", self.owner);
        self.balance
    }
}

fn main() {
    let mut account = BankAccount::new("Isha", 1000.0);
    println!("{}", account.summary());

    if account.deposit(250.0) {
        println!("Deposited 250.00");
    }

    if account.withdraw(400.0) {
        println!("Withdrew 400.00");
    }

    if !account.withdraw(5000.0) {
        println!("Withdrawal of 5000.00 was declined");
    }

    println!("Can afford 800.00: {}", account.can_afford(800.0));
    println!("{}", account.summary());

    let mut savings = BankAccount::empty("Isha");
    savings.deposit(100.0);
    println!("{}", savings.summary());

    let returned_funds = savings.close();
    println!("Returned funds: {returned_funds:.2}");
}

#[cfg(test)]
#[test]
fn deposit_increases_balance() {
    let mut account = BankAccount::new("Test", 100.0);
    assert!(account.deposit(50.0));
    assert_eq!(account.balance, 150.0);
}

#[cfg(test)]
#[test]
fn withdraw_rejects_insufficient_funds() {
    let mut account = BankAccount::new("Test", 100.0);
    assert!(!account.withdraw(150.0));
    assert_eq!(account.balance, 100.0);
}
