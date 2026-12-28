fn percentage_of(part: f64, total: f64) -> f64 {
    part / total * 100.0
}

fn amount_from_percentage(percentage: f64, amount: f64) -> f64 {
    amount * percentage / 100.0
}

fn percentage_change(old_value: f64, new_value: f64) -> f64 {
    (new_value - old_value) / old_value * 100.0
}

fn main() {
    let marks = 420.0;
    let maximum_marks = 500.0;
    println!(
        "{} out of {} is {}%.",
        marks,
        maximum_marks,
        percentage_of(marks, maximum_marks)
    );

    println!("15% of 200 is {}.", amount_from_percentage(15.0, 200.0));

    println!(
        "Change from 80 to 100 is {}%.",
        percentage_change(80.0, 100.0)
    );
    println!(
        "Change from 100 to 75 is {}%.",
        percentage_change(100.0, 75.0)
    );
}
