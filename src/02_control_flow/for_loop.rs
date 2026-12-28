fn sum_of_scores(scores: &[i32]) -> i32 {
    let mut total = 0;
    for score in scores {
        total += score;
    }
    total
}

fn main() {
    for step in 1..4 {
        println!("Step {}", step);
    }

    for round in 1..=3 {
        println!("Round {}", round);
    }

    for count in (1..=3).rev() {
        println!("Countdown {}", count);
    }

    let fruits = ["apple", "banana", "cherry"];
    for fruit in fruits {
        println!("Fruit: {}", fruit);
    }

    let scores = vec![70, 85, 90];

    for (index, score) in scores.iter().enumerate() {
        println!("Score {}: {}", index + 1, score);
    }

    println!("Total score: {}", sum_of_scores(&scores));
}
