#[derive(Clone, Copy)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Clone)]
struct Profile {
    username: String,
    location: Point,
}

fn describe_profile(profile: &Profile) -> String {
    format!(
        "{} at ({}, {})",
        profile.username, profile.location.x, profile.location.y
    )
}

fn main() {
    let first_number = 10;
    let second_number = first_number;
    println!("Copied integers: {first_number} and {second_number}");

    let start = Point { x: 2, y: 3 };
    let mut end = start;
    end.x = 8;
    println!("Start point: ({}, {})", start.x, start.y);
    println!("End point: ({}, {})", end.x, end.y);

    let language = String::from("Rust");
    let mut language_copy = language.clone();
    language_copy.push_str(" language");
    println!("Original: {language}, clone: {language_copy}");

    let profile = Profile {
        username: String::from("ravi"),
        location: start,
    };
    let mut cloned_profile = profile.clone();
    cloned_profile.username = String::from("meera");
    cloned_profile.location = end;

    println!("Original profile: {}", describe_profile(&profile));
    println!("Cloned profile: {}", describe_profile(&cloned_profile));
}
