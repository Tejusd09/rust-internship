fn consume_message(message: String) {
    println!("Consumed message: {message}");
}

fn add_exclamation(mut message: String) -> String {
    message.push('!');
    message
}

fn make_label(item: &str) -> String {
    format!("Item: {item}")
}

fn main() {
    let original = String::from("Rust ownership");

    let moved = original;
    println!("Moved value: {moved}");

    consume_message(moved);

    let label = make_label("Notebook");
    println!("{label}");

    let excited_label = add_exclamation(label);
    println!("Returned ownership: {excited_label}");

    let scores = vec![70, 85, 90];
    let transferred_scores = scores;
    println!("Transferred scores: {transferred_scores:?}");
}
