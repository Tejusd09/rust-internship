fn next_power_of_two(limit: u32) -> u32 {
    let mut power = 1;
    loop {
        if power >= limit {
            break power;
        }
        power *= 2;
    }
}

fn main() {
    let mut attempts = 0;
    let result = loop {
        attempts += 1;
        println!("Attempt {}", attempts);
        if attempts == 3 {
            break attempts * 10;
        }
    };
    println!("The loop returned {}.", result);

    for limit in [5, 16, 100] {
        println!("Power of two for {}: {}", limit, next_power_of_two(limit));
    }
}
