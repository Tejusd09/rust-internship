fn count_characters(text: &str) -> usize {
    text.chars().count()
}

fn print_items(items: &Vec<String>) {
    for item in items {
        println!("- {item}");
    }
}

fn doubled(number: &i32) -> i32 {
    *number * 2
}

fn main() {
    let course = String::from("Rust Programming");
    let length = count_characters(&course);
    println!("'{course}' has {length} characters");

    let first_view = &course;
    let second_view = &course;
    println!("First view: {first_view}");
    println!("Second view: {second_view}");

    let tools = vec![String::from("Editor"), String::from("Compiler")];
    print_items(&tools);
    println!("The caller still owns {} tools", tools.len());

    let value = 21;
    println!("Doubled value: {}", doubled(&value));
}
