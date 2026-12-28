const READ: u8 = 0b001;
const WRITE: u8 = 0b010;
const EXECUTE: u8 = 0b100;

fn main() {
    let permissions = READ | WRITE;
    println!("OR (|): {permissions:03b}");
    println!("AND (&) has write: {}", permissions & WRITE != 0);
    println!("XOR (^) toggle write: {:03b}", permissions ^ WRITE);
    println!("NOT (!) inverted: {:08b}", !permissions);
    println!("Left shift (<<): {:03b}", READ << 2);
    println!("Right shift (>>): {:03b}", EXECUTE >> 1);
}
