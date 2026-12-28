fn find_position(numbers: &[i32], target: i32) -> Option<usize> {
    numbers.iter().position(|&number| number == target)
}

fn sorted_ascending(numbers: &[i32]) -> Vec<i32> {
    let mut sorted = numbers.to_vec();
    sorted.sort();
    sorted
}

fn sorted_descending(numbers: &[i32]) -> Vec<i32> {
    let mut sorted = numbers.to_vec();
    sorted.sort_by(|a, b| b.cmp(a));
    sorted
}

fn main() {
    let mut numbers: Vec<i32> = Vec::new();
    for number in [42, 7, 19, 3] {
        numbers.push(number);
    }
    numbers.insert(1, 25);
    println!("Numbers: {numbers:?}");

    let removed = numbers.pop();
    println!("Removed with pop: {removed:?}");
    numbers.push(11);
    println!("Now: {numbers:?}, length {}", numbers.len());

    match numbers.get(2) {
        Some(value) => println!("Element at index 2: {value}"),
        None => println!("No element at index 2"),
    }

    println!("Contains 19: {}", numbers.contains(&19));
    match find_position(&numbers, 19) {
        Some(index) => println!("19 is at index {index}"),
        None => println!("19 was not found"),
    }

    let ascending = sorted_ascending(&numbers);
    println!("Ascending: {ascending:?}");
    println!("Descending: {:?}", sorted_descending(&numbers));

    match ascending.binary_search(&25) {
        Ok(index) => println!("Binary search found 25 at index {index}"),
        Err(_) => println!("25 was not found"),
    }

    let mut fruits = vec!["pear", "apple", "mango"];
    fruits.sort();
    println!("Sorted fruits: {fruits:?}");
}

#[cfg(test)]
#[test]
fn sorts_in_both_orders() {
    assert_eq!(sorted_ascending(&[3, 1, 2]), vec![1, 2, 3]);
    assert_eq!(sorted_descending(&[3, 1, 2]), vec![3, 2, 1]);
}

#[cfg(test)]
#[test]
fn finds_element_position() {
    assert_eq!(find_position(&[5, 6, 7], 6), Some(1));
    assert_eq!(find_position(&[5, 6, 7], 9), None);
}
