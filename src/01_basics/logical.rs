fn main() {
    let age = 22;
    let has_id_card = true;
    let is_member = false;

    let can_enter = age >= 18 && has_id_card;
    let gets_discount = is_member || age < 25;
    let is_guest = !is_member;

    println!("Age: {age}, has ID card: {has_id_card}, member: {is_member}");
    println!("Can enter (&&): {can_enter}");
    println!("Gets discount (||): {gets_discount}");
    println!("Is guest (!): {is_guest}");
}
