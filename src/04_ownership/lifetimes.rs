fn longest<'a>(first: &'a str, second: &'a str) -> &'a str {
    if first.len() >= second.len() {
        first
    } else {
        second
    }
}

fn announce<'a>(message: &'a str, prefix: &str) -> &'a str {
    println!("{prefix}");
    message
}

struct Highlight<'a> {
    text: &'a str,
    label: String,
}

impl<'a> Highlight<'a> {
    fn describe(&self) -> String {
        format!("{}: {}", self.label, self.text)
    }

    fn content(&self) -> &'a str {
        self.text
    }
}

fn main() {
    let short_word = String::from("cat");
    let long_word = String::from("elephant");
    println!("Longest word: {}", longest(&short_word, &long_word));

    let message = announce("Lifetimes keep references valid.", "Announcement:");
    println!("{message}");

    let paragraph = String::from("Rust is fast. Rust is safe.");
    let first_sentence = paragraph.split('.').next().unwrap_or("");
    let highlight = Highlight {
        text: first_sentence,
        label: String::from("Opening"),
    };
    println!("{}", highlight.describe());
    println!("Highlighted content: {}", highlight.content());
}
