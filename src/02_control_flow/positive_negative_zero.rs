fn describe_sign(number: i32) -> &'static str {
    if number > 0 {
        "positive"
    } else if number < 0 {
        "negative"
    } else {
        "zero"
    }
}

fn main() {
    for number in [15, -8, 0, 3] {
        println!("{} is {}.", number, describe_sign(number));
    }
}
