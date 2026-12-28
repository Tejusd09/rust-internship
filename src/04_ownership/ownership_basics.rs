fn create_greeting(name: &str) -> String {
    format!("Hello, {name}!")
}

fn show_inner_scope() {
    {
        let temporary_note = String::from("I only exist inside this block");
        println!("Inside the inner scope: {temporary_note}");
    }

    println!("The inner scope has ended.");
}

fn main() {
    let age: i32 = 21;
    let is_intern: bool = true;
    println!("Stack values: age = {age}, is_intern = {is_intern}");

    let greeting = create_greeting("Asha");
    println!("Heap-backed value: {greeting}");
    println!(
        "Length: {}, capacity: {}",
        greeting.len(),
        greeting.capacity()
    );

    let mut city = String::from("Pune");
    city.push_str(", India");
    println!("Grown String: {city}");

    show_inner_scope();

    println!("Rust's ownership rules:");
    println!("1. Each value has an owner.");
    println!("2. There can be only one owner at a time.");
    println!("3. When the owner goes out of scope, the value is dropped.");
}
