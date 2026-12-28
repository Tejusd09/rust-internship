fn first_word(sentence: &str) -> &str {
    for (index, character) in sentence.char_indices() {
        if character == ' ' {
            return &sentence[..index];
        }
    }
    sentence
}

fn sum_slice(numbers: &[i32]) -> i32 {
    let mut total = 0;
    for number in numbers {
        total += number;
    }
    total
}

fn main() {
    let sentence = String::from("Learning Rust slices");
    println!("Sentence: {sentence}");
    println!("First word: {}", first_word(&sentence));
    println!("Middle word: {}", &sentence[9..13]);
    println!("Last word: {}", &sentence[14..]);

    let literal = "Hello world";
    println!("First word of a literal: {}", first_word(literal));

    let numbers = [10, 20, 30, 40, 50];
    let middle = &numbers[1..4];
    println!("Middle slice: {middle:?}");
    println!("Sum of middle slice: {}", sum_slice(middle));
    println!("Sum of whole array: {}", sum_slice(&numbers));

    let mut readings = vec![3, 6];
    readings.push(9);
    println!("Sum of vector slice: {}", sum_slice(&readings[..2]));
}

#[cfg(test)]
#[test]
fn finds_first_word() {
    assert_eq!(first_word("hello rust"), "hello");
    assert_eq!(first_word("single"), "single");
}

#[cfg(test)]
#[test]
fn sums_a_slice() {
    assert_eq!(sum_slice(&[1, 2, 3]), 6);
}
