use serde::Serialize;

#[derive(Serialize)]
struct Address {
    city: String,
    country: String,
}

#[derive(Serialize)]
struct Employee {
    id: u32,
    name: String,

    address: Address,

    skills: Vec<String>,

    email: Option<String>,
}

#[derive(Serialize)]
struct Dimensions {
    width_cm: u32,
    height_cm: u32,
}

#[derive(Serialize)]
struct Product {
    id: u32,
    name: String,
    price: f64,
    dimensions: Dimensions,
    tags: Vec<String>,

    #[serde(skip_serializing_if = "Option::is_none")]
    discount_percent: Option<u8>,
}

fn sample_employee(id: u32, name: &str, email: Option<&str>) -> Employee {
    Employee {
        id,
        name: name.to_string(),
        address: Address {
            city: String::from("Seattle"),
            country: String::from("USA"),
        },
        skills: vec![String::from("Rust"), String::from("SQL")],
        email: email.map(String::from),
    }
}

fn sample_products() -> Vec<Product> {
    vec![
        Product {
            id: 101,
            name: String::from("Keyboard"),
            price: 49.99,
            dimensions: Dimensions {
                width_cm: 44,
                height_cm: 3,
            },
            tags: vec![String::from("electronics"), String::from("office")],
            discount_percent: Some(10),
        },
        Product {
            id: 102,
            name: String::from("Notebook"),
            price: 5.5,
            dimensions: Dimensions {
                width_cm: 15,
                height_cm: 21,
            },
            tags: vec![String::from("stationery")],
            discount_percent: None,
        },
    ]
}

fn to_pretty_json<T: Serialize>(value: &T) -> String {
    serde_json::to_string_pretty(value).expect("Could not convert to JSON")
}

fn main() {
    let employee = sample_employee(1, "Maya", Some("maya@example.com"));
    println!("Employee:");
    println!("{}", to_pretty_json(&employee));

    let team = vec![employee, sample_employee(2, "Leo", None)];
    println!("Team as a JSON array:");
    println!("{}", to_pretty_json(&team));

    let products = sample_products();
    println!("Products as a JSON array:");
    println!("{}", to_pretty_json(&products));

    let compact = serde_json::to_string(&products[0]).expect("Could not convert to JSON");
    println!("Compact JSON: {compact}");
}

#[cfg(test)]
#[test]
fn employee_serializes_nested_and_optional_fields() {
    let employee = sample_employee(7, "Ravi", None);
    let value = serde_json::to_value(&employee).expect("Could not convert to JSON");

    assert_eq!(value["id"], 7);
    assert_eq!(value["address"]["city"], "Seattle");
    assert_eq!(value["skills"][0], "Rust");
    assert!(value["email"].is_null());
}

#[cfg(test)]
#[test]
fn products_serialize_as_an_array() {
    let products = sample_products();
    let value = serde_json::to_value(&products).expect("Could not convert to JSON");

    assert!(value.is_array());
    assert_eq!(value[0]["discount_percent"], 10);
    assert!(value[1].get("discount_percent").is_none());
    assert_eq!(value[1]["dimensions"]["height_cm"], 21);
}

#[cfg(test)]
#[test]
fn pretty_json_contains_field_names() {
    let text = to_pretty_json(&sample_employee(3, "Ana", Some("ana@example.com")));
    assert!(text.contains("\"email\": \"ana@example.com\""));
}
