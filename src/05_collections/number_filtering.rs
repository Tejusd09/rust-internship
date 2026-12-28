fn even_numbers(numbers: &[i32]) -> Vec<i32> {
    numbers
        .iter()
        .copied()
        .filter(|number| number % 2 == 0)
        .collect()
}

fn odd_numbers(numbers: &[i32]) -> Vec<i32> {
    numbers
        .iter()
        .copied()
        .filter(|number| number % 2 != 0)
        .collect()
}

fn in_range(numbers: &[i32], low: i32, high: i32) -> Vec<i32> {
    numbers
        .iter()
        .copied()
        .filter(|&number| number >= low && number <= high)
        .collect()
}

fn multiples_of(numbers: &[i32], divisor: i32) -> Vec<i32> {
    numbers
        .iter()
        .copied()
        .filter(|number| number % divisor == 0)
        .collect()
}

fn main() {
    let numbers = vec![-8, 3, 12, -5, 20, 7, 15, 0, 9];
    println!("Numbers: {numbers:?}");
    println!("Even: {:?}", even_numbers(&numbers));
    println!("Odd: {:?}", odd_numbers(&numbers));
    println!("Between 0 and 10: {:?}", in_range(&numbers, 0, 10));
    println!("Multiples of 3: {:?}", multiples_of(&numbers, 3));

    let (negative, non_negative): (Vec<i32>, Vec<i32>) =
        numbers.iter().copied().partition(|&number| number < 0);
    println!("Negative: {negative:?}");
    println!("Zero or positive: {non_negative:?}");
}
