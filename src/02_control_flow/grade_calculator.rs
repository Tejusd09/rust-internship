fn calculate_grade(score: u32) -> char {
    match score {
        90..=100 => 'A',
        80..=89 => 'B',
        70..=79 => 'C',
        60..=69 => 'D',

        _ => 'F',
    }
}

fn average_score(scores: &[u32]) -> u32 {
    let mut total = 0;
    for score in scores {
        total += score;
    }
    total / scores.len() as u32
}

fn main() {
    let scores = [95, 84, 72, 65, 48];

    for score in scores {
        println!("Score {}: grade {}", score, calculate_grade(score));
    }

    let average = average_score(&scores);
    println!("Average {}: grade {}", average, calculate_grade(average));
}
