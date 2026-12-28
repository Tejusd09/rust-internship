struct Product {
    id: u32,
    name: String,
    category: String,
    price: f64,
    stock: u32,
}

impl Product {
    fn new(id: u32, name: &str, category: &str, price: f64, stock: u32) -> Self {
        Self {
            id,
            name: String::from(name),
            category: String::from(category),
            price,
            stock,
        }
    }

    fn is_in_stock(&self) -> bool {
        self.stock > 0
    }

    fn discounted_price(&self, percent: f64) -> f64 {
        let percent = percent.clamp(0.0, 100.0);
        self.price * (1.0 - percent / 100.0)
    }

    fn inventory_value(&self) -> f64 {
        self.price * f64::from(self.stock)
    }

    fn restock(&mut self, quantity: u32) {
        self.stock += quantity;
    }

    fn sell(&mut self, quantity: u32) -> bool {
        if quantity > self.stock {
            return false;
        }
        self.stock -= quantity;
        true
    }

    fn label(&self) -> String {
        let availability = if self.is_in_stock() {
            format!("{} in stock", self.stock)
        } else {
            String::from("out of stock")
        };
        format!(
            "#{} {} [{}] - {:.2} ({})",
            self.id, self.name, self.category, self.price, availability
        )
    }
}

fn total_inventory_value(products: &[Product]) -> f64 {
    products.iter().map(Product::inventory_value).sum()
}

fn main() {
    let mut catalog = vec![
        Product::new(1, "Wireless Mouse", "Electronics", 25.0, 10),
        Product::new(2, "Notebook", "Stationery", 4.5, 40),
        Product::new(3, "Desk Lamp", "Furniture", 32.0, 0),
    ];

    for product in &catalog {
        println!("{}", product.label());
    }

    if catalog[0].sell(3) {
        println!("Sold 3 units of {}", catalog[0].name);
    }

    if !catalog[2].sell(1) {
        println!("Cannot sell {}: not enough stock", catalog[2].name);
    }

    catalog[2].restock(5);
    println!("Restocked: {}", catalog[2].label());

    println!(
        "{} with 20% off: {:.2}",
        catalog[0].name,
        catalog[0].discounted_price(20.0)
    );

    println!(
        "Total inventory value: {:.2}",
        total_inventory_value(&catalog)
    );
}

#[cfg(test)]
#[test]
fn sell_reduces_stock_only_when_available() {
    let mut product = Product::new(1, "Pen", "Stationery", 2.0, 5);
    assert!(product.sell(2));
    assert_eq!(product.stock, 3);
    assert!(!product.sell(4));
    assert_eq!(product.stock, 3);
}

#[cfg(test)]
#[test]
fn discount_is_applied_to_price() {
    let product = Product::new(1, "Bag", "Accessories", 50.0, 1);
    assert_eq!(product.discounted_price(10.0), 45.0);
}
