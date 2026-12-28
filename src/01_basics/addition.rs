fn add(first: i32, second: i32) -> i32 {
    first + second
}

fn main() {
    let first_number = 25;
    let second_number = 17;
    let sum = add(first_number, second_number);

    println!("{first_number} + {second_number} = {sum}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_two_numbers() {
        assert_eq!(add(25, 17), 42);
    }
}
