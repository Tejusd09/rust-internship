fn append_suffix(title: &mut String, suffix: &str) {
    title.push_str(suffix);
}

fn deposit(balance: &mut i32, amount: i32) {
    *balance += amount;
}

fn add_task(tasks: &mut Vec<String>, task: &str) {
    tasks.push(task.to_string());
}

fn main() {
    let mut title = String::from("Rust");
    append_suffix(&mut title, " Basics");
    println!("Title: {title}");

    let mut balance = 100;
    deposit(&mut balance, 50);
    println!("Balance after deposit: {balance}");

    {
        let balance_ref = &mut balance;
        *balance_ref -= 20;
    }
    println!("Balance after withdrawal: {balance}");

    let mut tasks = vec![String::from("Read chapter 1")];
    add_task(&mut tasks, "Write a program");
    println!("Tasks: {tasks:?}");

    let task_view = &tasks;
    println!("Number of tasks: {}", task_view.len());
}
