use std::collections::HashMap;

struct Product {
    price: f64,
    quantity: u32,
}

fn add_product(inventory: &mut HashMap<String, Product>, name: &str, price: f64, quantity: u32) {
    inventory.insert(name.to_string(), Product { price, quantity });
}

fn restock(inventory: &mut HashMap<String, Product>, name: &str, amount: u32) -> bool {
    match inventory.get_mut(name) {
        Some(product) => {
            product.quantity += amount;
            true
        }
        None => false,
    }
}

fn sell(inventory: &mut HashMap<String, Product>, name: &str, amount: u32) -> bool {
    match inventory.get_mut(name) {
        Some(product) if product.quantity >= amount => {
            product.quantity -= amount;
            true
        }
        _ => false,
    }
}

fn inventory_value(inventory: &HashMap<String, Product>) -> f64 {
    inventory
        .values()
        .map(|product| product.price * product.quantity as f64)
        .sum()
}

fn print_inventory(inventory: &HashMap<String, Product>) {
    let mut entries: Vec<(&String, &Product)> = inventory.iter().collect();
    entries.sort_by(|a, b| a.0.cmp(b.0));
    for (name, product) in entries {
        println!(
            "{name}: {} in stock at {:.2} each",
            product.quantity, product.price
        );
    }
}

fn main() {
    let mut inventory = HashMap::new();
    add_product(&mut inventory, "Keyboard", 25.0, 10);
    add_product(&mut inventory, "Mouse", 12.5, 4);
    add_product(&mut inventory, "Monitor", 150.0, 3);
    print_inventory(&inventory);

    println!("Sold 2 mice: {}", sell(&mut inventory, "Mouse", 2));
    println!("Sold 5 monitors: {}", sell(&mut inventory, "Monitor", 5));
    println!(
        "Restocked keyboards: {}",
        restock(&mut inventory, "Keyboard", 5)
    );

    println!("Current inventory:");
    print_inventory(&inventory);
    println!("Total value: {:.2}", inventory_value(&inventory));

    let mut low_stock: Vec<&String> = inventory
        .iter()
        .filter(|(_, product)| product.quantity < 5)
        .map(|(name, _)| name)
        .collect();
    low_stock.sort();
    println!("Low stock: {low_stock:?}");
}
