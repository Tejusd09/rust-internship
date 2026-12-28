fn main() {
    let temperature_offset: i32 = -4;
    let item_count: u32 = 120;
    let population: u64 = 1_400_000_000;
    let index: usize = 3;

    let weight: f32 = 62.5;
    let price: f64 = 1499.99;

    let is_available: bool = true;
    let grade: char = 'A';

    println!("Signed integer (i32): {temperature_offset}");
    println!("Unsigned integer (u32): {item_count}");
    println!("Large integer (u64): {population}");
    println!("Index (usize): {index}");
    println!("Float (f32): {weight}");
    println!("Float (f64): {price}");
    println!("Boolean: {is_available}");
    println!("Character: {grade}");
}
