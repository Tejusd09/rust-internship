use std::fmt::Display;

fn largest<T: PartialOrd + Copy>(items: &[T]) -> Option<T> {
    let mut largest_item = match items.first() {
        Some(&first) => first,
        None => return None,
    };
    for &item in items {
        if item > largest_item {
            largest_item = item;
        }
    }
    Some(largest_item)
}

fn print_labeled<T: Display>(label: &str, value: T) {
    println!("{label}: {value}");
}

struct Container<T> {
    name: String,
    items: Vec<T>,
}

impl<T> Container<T> {
    fn new(name: &str) -> Self {
        Self {
            name: String::from(name),
            items: Vec::new(),
        }
    }

    fn add(&mut self, item: T) {
        self.items.push(item);
    }

    fn count(&self) -> usize {
        self.items.len()
    }
}

impl<T: Display> Container<T> {
    fn print_all(&self) {
        println!("{} ({} items):", self.name, self.count());
        for item in &self.items {
            println!("  - {item}");
        }
    }
}

fn describe_pair<A, B>(first: A, second: B) -> String
where
    A: Display,
    B: Display,
{
    format!("({first}, {second})")
}

fn main() {
    if let Some(value) = largest(&[12, 45, 7, 30]) {
        print_labeled("Largest integer", value);
    }

    if let Some(value) = largest(&[2.5, 9.75, 4.0]) {
        print_labeled("Largest decimal", value);
    }

    if let Some(value) = largest(&['r', 'u', 's', 't']) {
        print_labeled("Largest character", value);
    }

    let mut scores = Container::new("Scores");
    scores.add(88);
    scores.add(92);
    scores.add(76);
    scores.print_all();

    let mut languages = Container::new("Languages");
    languages.add("Rust");
    languages.add("Python");
    languages.print_all();

    println!("Pair: {}", describe_pair("Version", 2024));
}

#[cfg(test)]
#[test]
fn largest_finds_maximum() {
    assert_eq!(largest(&[3, 9, 4]), Some(9));
    assert_eq!(largest::<i32>(&[]), None);
}

#[cfg(test)]
#[test]
fn container_counts_items() {
    let mut container = Container::new("Test");
    container.add(1);
    container.add(2);
    assert_eq!(container.count(), 2);
}
