fn even_squares(numbers: &[i32]) -> Vec<i32> {
    numbers
        .iter()
        .filter(|&&number| number % 2 == 0)
        .map(|&number| number * number)
        .collect()
}

fn total(numbers: &[i32]) -> i32 {
    numbers.iter().sum()
}

fn sum_of_squares(numbers: &[i32]) -> i32 {
    numbers
        .iter()
        .fold(0, |accumulator, &number| accumulator + number * number)
}

fn longest_word(words: &[&str]) -> String {
    words.iter().fold(String::new(), |longest, word| {
        if word.len() > longest.len() {
            word.to_string()
        } else {
            longest
        }
    })
}

fn main() {
    let numbers = vec![1, 2, 3, 4, 5, 6];
    println!("Numbers: {numbers:?}");

    for number in numbers.iter() {
        print!("{number} ");
    }
    println!();

    let doubled: Vec<i32> = numbers.iter().map(|number| number * 2).collect();
    println!("Doubled: {doubled:?}");

    let above_three: Vec<i32> = numbers
        .iter()
        .copied()
        .filter(|&number| number > 3)
        .collect();
    println!("Above three: {above_three:?}");

    println!("Even squares: {:?}", even_squares(&numbers));
    println!("Sum: {}", total(&numbers));
    println!("Sum of squares: {}", sum_of_squares(&numbers));

    let words = ["rust", "iterator", "map"];
    let lengths: Vec<usize> = words.iter().map(|word| word.len()).collect();
    println!("Word lengths: {lengths:?}");
    println!("Longest word: {}", longest_word(&words));
}

#[cfg(test)]
#[test]
fn computes_even_squares() {
    assert_eq!(even_squares(&[1, 2, 3, 4]), vec![4, 16]);
}

#[cfg(test)]
#[test]
fn computes_total_and_sum_of_squares() {
    assert_eq!(total(&[2, 3, 4]), 9);
    assert_eq!(sum_of_squares(&[2, 3, 4]), 29);
}
