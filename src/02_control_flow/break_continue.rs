fn find_position(numbers: &[i32], target: i32) -> usize {
    let mut position = numbers.len();
    for (index, number) in numbers.iter().enumerate() {
        if *number == target {
            position = index;

            break;
        }
    }
    position
}

fn main() {
    for number in 1..=20 {
        if number % 2 == 0 {
            continue;
        }
        if number > 9 {
            break;
        }
        println!("Odd number: {}", number);
    }

    let numbers = [4, 8, 15, 16, 23, 42];
    let target = 16;
    println!(
        "{} is at index {}.",
        target,
        find_position(&numbers, target)
    );
}
