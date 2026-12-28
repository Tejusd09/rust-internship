fn main() {
    let whole_number: i32 = 7;
    let decimal_number = whole_number as f64;
    println!("i32 to f64: {decimal_number:.1}");

    let measurement = 9.8;
    let truncated = measurement as i32;
    println!("f64 to i32: {truncated}");

    let small_value: u8 = 200;
    let large_value = u32::from(small_value);
    println!("u8 to u32: {large_value}");

    let letter = 'A';
    let code = letter as u32;
    println!("char to code point: {code}");
}
