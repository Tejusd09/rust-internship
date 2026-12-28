use serde::Deserialize;

#[derive(Deserialize)]
struct Address {
    city: String,
    country: String,
}

#[derive(Deserialize)]
struct Employee {
    id: u32,
    name: String,
    address: Address,
    skills: Vec<String>,

    email: Option<String>,
}

#[derive(Deserialize)]
struct Dimensions {
    width_cm: u32,
    height_cm: u32,
}

#[derive(Deserialize)]
struct Product {
    id: u32,
    name: String,
    price: f64,
    dimensions: Dimensions,
    tags: Vec<String>,
    discount_percent: Option<u8>,
}

const EMPLOYEES_JSON: &str = r#"[
    {
        "id": 1,
        "name": "Maya",
        "address": { "city": "Seattle", "country": "USA" },
        "skills": ["Rust", "SQL"],
        "email": "maya@example.com"
    },
    {
        "id": 2,
        "name": "Leo",
        "address": { "city": "Austin", "country": "USA" },
        "skills": ["Testing"]
    }
]"#;

const PRODUCTS_JSON: &str = r#"[
    {
        "id": 101,
        "name": "Keyboard",
        "price": 50.0,
        "dimensions": { "width_cm": 44, "height_cm": 3 },
        "tags": ["electronics", "office"],
        "discount_percent": 10
    },
    {
        "id": 102,
        "name": "Notebook",
        "price": 5.5,
        "dimensions": { "width_cm": 15, "height_cm": 21 },
        "tags": ["stationery"],
        "discount_percent": null
    }
]"#;

fn parse_employees(text: &str) -> Result<Vec<Employee>, serde_json::Error> {
    serde_json::from_str(text)
}

fn parse_products(text: &str) -> Result<Vec<Product>, serde_json::Error> {
    serde_json::from_str(text)
}

fn final_price(product: &Product) -> f64 {
    let discount = product.discount_percent.unwrap_or(0);
    product.price * (100.0 - f64::from(discount)) / 100.0
}

fn print_employee(employee: &Employee) {
    let email = employee.email.as_deref().unwrap_or("no email");
    println!(
        "#{} {} from {}, {} ({email})",
        employee.id, employee.name, employee.address.city, employee.address.country
    );
    println!("   Skills: {}", employee.skills.join(", "));
}

fn print_product(product: &Product) {
    println!(
        "#{} {}: {:.2} -> {:.2} ({}x{} cm)",
        product.id,
        product.name,
        product.price,
        final_price(product),
        product.dimensions.width_cm,
        product.dimensions.height_cm
    );
    println!("   Tags: {}", product.tags.join(", "));
}

fn main() {
    let employees = parse_employees(EMPLOYEES_JSON).expect("Could not read employees");
    println!("Employees:");
    for employee in &employees {
        print_employee(employee);
    }

    let products = parse_products(PRODUCTS_JSON).expect("Could not read products");
    println!("Products:");
    for product in &products {
        print_product(product);
    }
}

#[cfg(test)]
#[test]
fn employees_are_read_from_json() {
    let employees = parse_employees(EMPLOYEES_JSON).expect("Could not read employees");

    assert_eq!(employees.len(), 2);
    assert_eq!(employees[0].name, "Maya");
    assert_eq!(employees[1].address.city, "Austin");
    assert_eq!(employees[0].skills, vec!["Rust", "SQL"]);
    assert_eq!(employees[0].email.as_deref(), Some("maya@example.com"));
    assert_eq!(employees[1].email, None);
}

#[cfg(test)]
#[test]
fn products_are_read_from_json() {
    let products = parse_products(PRODUCTS_JSON).expect("Could not read products");

    assert_eq!(products.len(), 2);
    assert_eq!(products[0].dimensions.width_cm, 44);
    assert_eq!(products[0].tags.len(), 2);
    assert_eq!(products[1].discount_percent, None);
    assert_eq!(final_price(&products[0]), 45.0);
    assert_eq!(final_price(&products[1]), 5.5);
}

#[cfg(test)]
#[test]
fn single_employee_can_be_read() {
    let text = r#"{
        "id": 9,
        "name": "Ana",
        "address": { "city": "Denver", "country": "USA" },
        "skills": []
    }"#;
    let employee: Employee = serde_json::from_str(text).expect("Could not read employee");

    assert_eq!(employee.id, 9);
    assert!(employee.skills.is_empty());
}
