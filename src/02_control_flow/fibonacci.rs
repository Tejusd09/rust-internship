fn fibonacci_sequence(count: usize) -> Vec<u64> {
    let mut sequence = Vec::new();
    let mut current = 0;
    let mut next = 1;

    for _ in 0..count {
        sequence.push(current);

        let following = current + next;
        current = next;
        next = following;
    }

    sequence
}

fn main() {
    let count = 10;
    let sequence = fibonacci_sequence(count);

    println!("First {} Fibonacci numbers:", count);
    for term in sequence {
        print!("{} ", term);
    }
    println!();
}
