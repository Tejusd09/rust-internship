use std::collections::HashSet;

fn unique_sorted(numbers: &[i32]) -> Vec<i32> {
    let mut result = numbers.to_vec();
    result.sort();
    result.dedup();
    result
}

fn unique_in_order(numbers: &[i32]) -> Vec<i32> {
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    for &number in numbers {
        if seen.insert(number) {
            result.push(number);
        }
    }
    result
}

fn unique_names(names: &[&str]) -> Vec<String> {
    let mut seen = HashSet::new();
    let mut result = Vec::new();
    for &name in names {
        if seen.insert(name) {
            result.push(name.to_string());
        }
    }
    result
}

fn main() {
    let numbers = vec![5, 3, 5, 1, 3, 9, 1, 7];
    println!("Original: {numbers:?}");
    println!("Unique and sorted: {:?}", unique_sorted(&numbers));
    println!("Unique in original order: {:?}", unique_in_order(&numbers));

    let names = ["Asha", "Ben", "Asha", "Chen", "Ben"];
    println!("Names: {names:?}");
    println!("Unique names: {:?}", unique_names(&names));
}

#[cfg(test)]
#[test]
fn removes_duplicates() {
    assert_eq!(unique_sorted(&[3, 1, 3, 2]), vec![1, 2, 3]);
    assert_eq!(unique_in_order(&[3, 1, 3, 2]), vec![3, 1, 2]);
}
