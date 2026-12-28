use std::collections::HashMap;

fn print_sorted(scores: &HashMap<String, i32>) {
    let mut names: Vec<&String> = scores.keys().collect();
    names.sort();
    for name in names {
        println!("{name}: {}", scores[name]);
    }
}

fn add_points(scores: &mut HashMap<String, i32>, name: &str, points: i32) {
    let score = scores.entry(name.to_string()).or_insert(0);
    *score += points;
}

fn main() {
    let mut scores: HashMap<String, i32> = HashMap::new();
    scores.insert(String::from("Blue"), 10);
    scores.insert(String::from("Red"), 25);
    scores.insert(String::from("Green"), 15);
    print_sorted(&scores);

    match scores.get("Red") {
        Some(score) => println!("Red has {score} points"),
        None => println!("Red is not in the map"),
    }

    println!("Has Yellow: {}", scores.contains_key("Yellow"));

    add_points(&mut scores, "Blue", 5);
    add_points(&mut scores, "Yellow", 8);
    println!("After adding points:");
    print_sorted(&scores);

    scores.remove("Green");
    println!("After removing Green:");
    print_sorted(&scores);
    println!("Teams left: {}", scores.len());
}
