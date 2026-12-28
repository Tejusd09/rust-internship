use std::sync::{Arc, Mutex};
use std::thread;

struct BankAccount {
    balance: u32,
    deposits: u32,
}

impl BankAccount {
    fn deposit(&mut self, amount: u32) {
        self.balance += amount;
        self.deposits += 1;
    }
}

fn main() {
    let account = Arc::new(Mutex::new(BankAccount {
        balance: 0,
        deposits: 0,
    }));

    let mut handles = Vec::new();
    for _ in 0..4 {
        let shared_account = Arc::clone(&account);
        let handle = thread::spawn(move || {
            for _ in 0..5 {
                let mut guard = shared_account.lock().expect("The mutex was poisoned");
                guard.deposit(10);
            }
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().expect("A worker thread panicked");
    }

    let final_account = account.lock().expect("The mutex was poisoned");
    println!("Deposits made: {}", final_account.deposits);
    println!("Final balance: {}", final_account.balance);
}
