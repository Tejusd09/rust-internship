use std::collections::HashMap;

fn count_words(text: &str) -> HashMap<String, usize> {
    let mut counts = HashMap::new();
    for raw_word in text.split_whitespace() {
        let word = raw_word
            .trim_matches(|character: char| !character.is_alphanumeric())
            .to_lowercase();
        if !word.is_empty() {
            *counts.entry(word).or_insert(0) += 1;
        }
    }
    counts
}

fn ranked_words(counts: &HashMap<String, usize>) -> Vec<(String, usize)> {
    let mut ranked: Vec<(String, usize)> = counts
        .iter()
        .map(|(word, &count)| (word.clone(), count))
        .collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    ranked
}

fn main() {
    let text = "Rust is fast, and Rust is safe. Learning Rust is fun!";
    println!("Text: {text}");

    let counts = count_words(text);
    let ranked = ranked_words(&counts);
    for (word, count) in &ranked {
        println!("{word}: {count}");
    }

    println!("Unique words: {}", counts.len());
    if let Some((word, count)) = ranked.first() {
        println!("Most frequent: {word} ({count})");
    }
}

#[cfg(test)]
#[test]
fn counts_words_ignoring_case_and_punctuation() {
    let counts = count_words("Hello, hello world!");
    assert_eq!(counts.get("hello"), Some(&2));
    assert_eq!(counts.get("world"), Some(&1));
    assert_eq!(ranked_words(&counts)[0], (String::from("hello"), 2));
}
