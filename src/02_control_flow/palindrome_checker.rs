fn is_number_palindrome(number: u32) -> bool {
    let mut remaining = number;
    let mut reversed = 0;
    while remaining > 0 {
        reversed = reversed * 10 + remaining % 10;
        remaining /= 10;
    }
    number == reversed
}

fn is_word_palindrome(word: &str) -> bool {
    let lowercase_word = word.to_lowercase();
    let reversed_word: String = lowercase_word.chars().rev().collect();
    lowercase_word == reversed_word
}

fn report(value: &str, is_palindrome: bool) {
    if is_palindrome {
        println!("{} is a palindrome.", value);
    } else {
        println!("{} is not a palindrome.", value);
    }
}

fn main() {
    for number in [121, 1221, 123] {
        report(&number.to_string(), is_number_palindrome(number));
    }

    for word in ["level", "Racecar", "rust"] {
        report(word, is_word_palindrome(word));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_numbers() {
        assert!(is_number_palindrome(121));
        assert!(!is_number_palindrome(123));
    }

    #[test]
    fn checks_words() {
        assert!(is_word_palindrome("Racecar"));
        assert!(!is_word_palindrome("rust"));
    }
}
