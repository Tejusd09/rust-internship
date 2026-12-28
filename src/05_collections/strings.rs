fn shout(text: &str) -> String {
    format!("{}!", text.to_uppercase())
}

fn reverse_text(text: &str) -> String {
    text.chars().rev().collect()
}

fn capitalize_first(word: &str) -> String {
    let mut characters = word.chars();
    match characters.next() {
        Some(first) => first.to_uppercase().collect::<String>() + characters.as_str(),
        None => String::new(),
    }
}

fn main() {
    let literal: &str = "rust";
    let mut owned: String = literal.to_string();
    owned.push_str(" programming");
    owned.push('.');
    println!("Owned String: {owned}");

    println!("{}", shout(literal));
    println!("{}", shout(&owned));

    let padded = "   Hello, World   ";
    let trimmed = padded.trim();
    println!("Trimmed: '{trimmed}'");
    println!("Lowercase: {}", trimmed.to_lowercase());
    println!("Replaced: {}", trimmed.replace("World", "Rust"));
    println!("Starts with Hello: {}", trimmed.starts_with("Hello"));
    println!("Contains World: {}", trimmed.contains("World"));

    let csv = "apple,banana,cherry";
    let parts: Vec<&str> = csv.split(',').collect();
    println!("Split parts: {parts:?}");
    println!("Joined: {}", parts.join(" | "));

    println!("Reversed: {}", reverse_text("stressed"));
    println!("Capitalized: {}", capitalize_first("intern"));

    let accented = "café";
    println!(
        "'{accented}' uses {} bytes and {} characters",
        accented.len(),
        accented.chars().count()
    );

    let full_name = String::from("Ada") + " " + "Lovelace";
    println!("Concatenated: {full_name}");
}
