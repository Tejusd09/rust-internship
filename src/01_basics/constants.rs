const MAX_LOGIN_ATTEMPTS: u32 = 5;
const TAX_RATE: f64 = 0.18;
const COMPANY_NAME: &str = "RustWorks";

fn main() {
    let price = 200.0;
    let total = price + price * TAX_RATE;

    println!("Company: {COMPANY_NAME}");
    println!("Maximum login attempts: {MAX_LOGIN_ATTEMPTS}");
    println!("Price with tax: {total:.2}");
}
