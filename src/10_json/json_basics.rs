use serde_json::{Value, json};

fn build_library() -> Value {
    json!({
        "name": "City Library",
        "is_open": true,
        "floors": 3,
        "genres": ["Fiction", "History", "Science"],
        "address": {
            "city": "Boston"
        }
    })
}

fn parse_json(text: &str) -> Value {
    serde_json::from_str(text).expect("The text is not valid JSON")
}

fn describe_value(value: &Value) -> &'static str {
    match value {
        Value::Null => "null",
        Value::Bool(_) => "boolean",
        Value::Number(_) => "number",
        Value::String(_) => "string",
        Value::Array(_) => "array",
        Value::Object(_) => "object",
    }
}

fn count_genres(library: &Value) -> usize {
    match library["genres"].as_array() {
        Some(genres) => genres.len(),
        None => 0,
    }
}

fn main() {
    let mut library = build_library();

    let name = library["name"].as_str().unwrap_or("Unknown");
    let floors = library["floors"].as_u64().unwrap_or(0);
    let is_open = library["is_open"].as_bool().unwrap_or(false);
    let city = library["address"]["city"].as_str().unwrap_or("Unknown");

    println!("{name} in {city} has {floors} floors (open: {is_open})");
    println!("Number of genres: {}", count_genres(&library));

    println!("name is a {}", describe_value(&library["name"]));
    println!("floors is a {}", describe_value(&library["floors"]));
    println!("is_open is a {}", describe_value(&library["is_open"]));
    println!("genres is an {}", describe_value(&library["genres"]));
    println!("address is an {}", describe_value(&library["address"]));

    println!("phone is {}", describe_value(&library["phone"]));

    library["floors"] = json!(4);
    let pretty = serde_json::to_string_pretty(&library).expect("Could not format JSON");
    println!("{pretty}");

    let member = parse_json(r#"{"member": "Asha", "borrowed": 2}"#);
    println!("Parsed member: {member}");
}

#[cfg(test)]
#[test]
fn library_has_expected_fields() {
    let library = build_library();
    assert_eq!(library["name"], "City Library");
    assert_eq!(library["address"]["city"], "Boston");
    assert_eq!(count_genres(&library), 3);
}

#[cfg(test)]
#[test]
fn parsed_text_becomes_a_value() {
    let value = parse_json(r#"{"count": 5}"#);
    assert_eq!(value["count"].as_u64(), Some(5));
    assert_eq!(describe_value(&value), "object");
}

#[cfg(test)]
#[test]
fn missing_genres_count_as_zero() {
    let empty = json!({});
    assert_eq!(count_genres(&empty), 0);
    assert_eq!(describe_value(&empty["genres"]), "null");
}
