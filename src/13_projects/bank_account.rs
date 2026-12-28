use std::io::{self, Write};
use std::process;

const MAX_DEPOSIT: u64 = 100_000 * 100;

#[derive(Clone, Copy, PartialEq)]
enum AccountType {
    Savings,
    Current,
}

impl AccountType {
    fn from_choice(choice: &str) -> Option<Self> {
        match choice {
            "1" => Some(AccountType::Savings),
            "2" => Some(AccountType::Current),
            _ => None,
        }
    }

    fn label(self) -> &'static str {
        match self {
            AccountType::Savings => "Savings",
            AccountType::Current => "Current",
        }
    }

    fn withdrawal_limit(self) -> u64 {
        match self {
            AccountType::Savings => 10_000 * 100,
            AccountType::Current => 50_000 * 100,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum TransactionKind {
    Deposit,
    Withdrawal,
}

impl TransactionKind {
    fn label(self) -> &'static str {
        match self {
            TransactionKind::Deposit => "Deposit",
            TransactionKind::Withdrawal => "Withdrawal",
        }
    }
}

struct Transaction {
    kind: TransactionKind,
    amount: u64,
    balance_after: u64,
}

enum TransactionError {
    ZeroAmount,
    OverLimit(u64),
    InsufficientFunds,
}

impl TransactionError {
    fn message(&self) -> String {
        match self {
            TransactionError::ZeroAmount => String::from("The amount must be greater than zero."),
            TransactionError::OverLimit(limit) => {
                format!("The amount is above the limit of {}.", format_money(*limit))
            }
            TransactionError::InsufficientFunds => {
                String::from("There is not enough balance for this withdrawal.")
            }
        }
    }
}

struct BankAccount {
    number: u32,
    holder: String,
    account_type: AccountType,
    balance: u64,
    transactions: Vec<Transaction>,
}

impl BankAccount {
    fn new(number: u32, holder: &str, account_type: AccountType) -> Self {
        Self {
            number,
            holder: holder.to_string(),
            account_type,
            balance: 0,
            transactions: Vec::new(),
        }
    }

    fn balance(&self) -> u64 {
        self.balance
    }

    fn deposit(&mut self, amount: u64) -> Result<(), TransactionError> {
        if amount == 0 {
            return Err(TransactionError::ZeroAmount);
        }
        if amount > MAX_DEPOSIT {
            return Err(TransactionError::OverLimit(MAX_DEPOSIT));
        }
        self.balance += amount;
        self.record(TransactionKind::Deposit, amount);
        Ok(())
    }

    fn withdraw(&mut self, amount: u64) -> Result<(), TransactionError> {
        if amount == 0 {
            return Err(TransactionError::ZeroAmount);
        }
        let limit = self.account_type.withdrawal_limit();
        if amount > limit {
            return Err(TransactionError::OverLimit(limit));
        }
        if amount > self.balance {
            return Err(TransactionError::InsufficientFunds);
        }
        self.balance -= amount;
        self.record(TransactionKind::Withdrawal, amount);
        Ok(())
    }

    fn record(&mut self, kind: TransactionKind, amount: u64) {
        self.transactions.push(Transaction {
            kind,
            amount,
            balance_after: self.balance,
        });
    }

    fn display(&self) {
        println!("Account number: {}", self.number);
        println!("Holder: {}", self.holder);
        println!("Type: {}", self.account_type.label());
        println!("Balance: {}", format_money(self.balance));

        if self.transactions.is_empty() {
            println!("No transactions yet.");
            return;
        }
        println!("Transactions:");
        for transaction in &self.transactions {
            println!(
                "  {:<10} {:>12}  Balance: {}",
                transaction.kind.label(),
                format_money(transaction.amount),
                format_money(transaction.balance_after)
            );
        }
    }
}

struct Bank {
    accounts: Vec<BankAccount>,
    next_number: u32,
}

impl Bank {
    fn new() -> Self {
        Self {
            accounts: Vec::new(),
            next_number: 1001,
        }
    }

    fn create_account(
        &mut self,
        holder: &str,
        account_type: AccountType,
        opening_deposit: u64,
    ) -> Result<u32, TransactionError> {
        let mut account = BankAccount::new(self.next_number, holder, account_type);

        if opening_deposit > 0 {
            account.deposit(opening_deposit)?;
        }
        let number = account.number;
        self.accounts.push(account);
        self.next_number += 1;
        Ok(number)
    }

    fn find(&self, number: u32) -> Option<&BankAccount> {
        self.accounts
            .iter()
            .find(|account| account.number == number)
    }

    fn find_mut(&mut self, number: u32) -> Option<&mut BankAccount> {
        self.accounts
            .iter_mut()
            .find(|account| account.number == number)
    }
}

fn format_money(cents: u64) -> String {
    format!("{}.{:02}", cents / 100, cents % 100)
}

fn parse_money(text: &str) -> Option<u64> {
    let text = text.trim();
    let (whole, fraction) = match text.split_once('.') {
        Some(parts) => parts,
        None => (text, ""),
    };

    if whole.is_empty() || !whole.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    if fraction.len() > 2 || !fraction.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }

    let whole_amount = whole.parse::<u64>().ok()?;
    let cents = match fraction.len() {
        0 => 0,
        1 => fraction.parse::<u64>().ok()? * 10,
        _ => fraction.parse::<u64>().ok()?,
    };
    whole_amount.checked_mul(100)?.checked_add(cents)
}

fn read_line(prompt: &str) -> String {
    print!("{prompt}");
    let _ = io::stdout().flush();

    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(0) => {
            println!("\nNo more input. Goodbye!");
            process::exit(0);
        }
        Ok(_) => input.trim().to_string(),
        Err(_) => {
            println!("\nCould not read input. Goodbye!");
            process::exit(0);
        }
    }
}

fn read_holder() -> String {
    loop {
        let input = read_line("Enter account holder name: ");
        if input.chars().any(char::is_alphabetic) {
            return input;
        }
        println!("Please enter a name that contains letters.");
    }
}

fn read_account_type() -> AccountType {
    loop {
        let input = read_line("Account type (1 = Savings, 2 = Current): ");
        match AccountType::from_choice(&input) {
            Some(account_type) => return account_type,
            None => println!("Please choose 1 for Savings or 2 for Current."),
        }
    }
}

fn read_money(prompt: &str) -> u64 {
    loop {
        let input = read_line(prompt);
        match parse_money(&input) {
            Some(amount) => return amount,
            None => println!("Please enter a valid amount, such as 250 or 19.50."),
        }
    }
}

fn read_account_number() -> u32 {
    loop {
        let input = read_line("Enter account number: ");
        match input.parse::<u32>() {
            Ok(number) => return number,
            Err(_) => println!("Please enter the account number using digits only."),
        }
    }
}

fn create_account(bank: &mut Bank) {
    let holder = read_holder();
    let account_type = read_account_type();
    let opening_deposit = read_money("Enter opening deposit (0 for none): ");

    match bank.create_account(&holder, account_type, opening_deposit) {
        Ok(number) => println!("Account created. Your account number is {number}."),
        Err(error) => println!("{}", error.message()),
    }
}

fn make_transaction(bank: &mut Bank, kind: TransactionKind) {
    let number = read_account_number();
    let Some(account) = bank.find_mut(number) else {
        println!("No account found with that number.");
        return;
    };

    let amount = read_money("Enter amount: ");
    let outcome = match kind {
        TransactionKind::Deposit => account.deposit(amount),
        TransactionKind::Withdrawal => account.withdraw(amount),
    };

    match outcome {
        Ok(()) => println!(
            "{} successful. New balance: {}",
            kind.label(),
            format_money(account.balance())
        ),
        Err(error) => println!("{}", error.message()),
    }
}

fn check_balance(bank: &Bank) {
    let number = read_account_number();
    match bank.find(number) {
        Some(account) => println!("Current balance: {}", format_money(account.balance())),
        None => println!("No account found with that number."),
    }
}

fn show_account(bank: &Bank) {
    let number = read_account_number();
    match bank.find(number) {
        Some(account) => account.display(),
        None => println!("No account found with that number."),
    }
}

fn print_menu() {
    println!("\nBank Account");
    println!("1. Create account");
    println!("2. Deposit");
    println!("3. Withdraw");
    println!("4. Check balance");
    println!("5. Display account information");
    println!("6. Exit");
}

fn main() {
    let mut bank = Bank::new();

    loop {
        print_menu();
        let choice = read_line("Choose an option (1-6): ");

        match choice.as_str() {
            "1" => create_account(&mut bank),
            "2" => make_transaction(&mut bank, TransactionKind::Deposit),
            "3" => make_transaction(&mut bank, TransactionKind::Withdrawal),
            "4" => check_balance(&bank),
            "5" => show_account(&bank),
            "6" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid choice. Please pick a number from 1 to 6."),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deposits_and_withdrawals_change_the_balance() {
        let mut account = BankAccount::new(1, "Asha", AccountType::Savings);
        assert!(account.deposit(50_000).is_ok());
        assert!(account.withdraw(20_000).is_ok());
        assert_eq!(account.balance(), 30_000);
        assert_eq!(account.transactions.len(), 2);
        assert!(account.transactions[1].kind == TransactionKind::Withdrawal);
    }

    #[test]
    fn invalid_transactions_are_rejected() {
        let mut account = BankAccount::new(1, "Asha", AccountType::Savings);
        assert!(matches!(
            account.deposit(0),
            Err(TransactionError::ZeroAmount)
        ));
        assert!(matches!(
            account.withdraw(100),
            Err(TransactionError::InsufficientFunds)
        ));
        assert!(matches!(
            account.withdraw(2_000_000),
            Err(TransactionError::OverLimit(_))
        ));
        assert_eq!(account.balance(), 0);
    }

    #[test]
    fn bank_assigns_unique_account_numbers() {
        let mut bank = Bank::new();
        assert!(
            bank.create_account("Asha", AccountType::Savings, 1_000)
                .is_ok()
        );
        assert!(bank.create_account("Ravi", AccountType::Current, 0).is_ok());
        assert_eq!(bank.find(1001).map(BankAccount::balance), Some(1_000));
        assert!(bank.find(1002).is_some());
    }

    #[test]
    fn money_is_parsed_and_formatted() {
        assert_eq!(parse_money("19.5"), Some(1_950));
        assert_eq!(parse_money("-5"), None);
        assert_eq!(parse_money("1.234"), None);
        assert_eq!(format_money(1_950), "19.50");
    }
}
