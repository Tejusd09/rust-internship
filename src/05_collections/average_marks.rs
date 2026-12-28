fn average(marks: &[u32]) -> Option<f64> {
    if marks.is_empty() {
        return None;
    }
    let total: u32 = marks.iter().sum();
    Some(total as f64 / marks.len() as f64)
}

fn above_average(marks: &[u32]) -> Vec<u32> {
    match average(marks) {
        Some(mean) => marks
            .iter()
            .copied()
            .filter(|&mark| mark as f64 > mean)
            .collect(),
        None => Vec::new(),
    }
}

fn main() {
    let class_marks = vec![78, 85, 92, 64, 71];
    println!("Class marks: {class_marks:?}");
    if let Some(mean) = average(&class_marks) {
        println!("Class average: {mean:.2}");
    }
    println!("Above average: {:?}", above_average(&class_marks));

    let subjects = vec![
        ("Aarav", vec![80, 90, 70]),
        ("Diya", vec![95, 88, 91]),
        ("Kabir", vec![60, 72, 66]),
    ];
    for (name, marks) in &subjects {
        if let Some(mean) = average(marks) {
            println!("{name}'s average: {mean:.2}");
        }
    }

    match average(&[]) {
        Some(mean) => println!("Average: {mean:.2}"),
        None => println!("No marks available to average"),
    }
}

#[cfg(test)]
#[test]
fn computes_average() {
    assert_eq!(average(&[50, 100]), Some(75.0));
    assert_eq!(average(&[]), None);
    assert_eq!(above_average(&[50, 100]), vec![100]);
}
