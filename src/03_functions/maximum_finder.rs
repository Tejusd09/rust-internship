fn find_maximum(numbers: &[i32]) -> i32 {
    let mut maximum = numbers[0];
    for number in numbers {
        if *number > maximum {
            maximum = *number;
        }
    }
    maximum
}

fn maximum_of_two(first: i32, second: i32) -> i32 {
    if first > second { first } else { second }
}

fn main() {
    println!("Maximum of 14 and 9: {}", maximum_of_two(14, 9));

    let scores = [67, 89, 45, 92, 78];
    println!("Highest score: {}", find_maximum(&scores));

    let temperatures = vec![-8, -3, -12, -5];
    println!("Warmest temperature: {}", find_maximum(&temperatures));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_maximum_in_slice() {
        assert_eq!(find_maximum(&[3, 11, 7]), 11);
        assert_eq!(find_maximum(&[-4, -9]), -4);
    }
}
