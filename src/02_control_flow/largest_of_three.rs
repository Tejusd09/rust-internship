fn largest(first: i32, second: i32, third: i32) -> i32 {
    if first >= second && first >= third {
        first
    } else if second >= third {
        second
    } else {
        third
    }
}

fn main() {
    let samples = [(10, 25, 7), (42, 18, 30), (-5, -2, -9), (6, 6, 1)];

    for (first, second, third) in samples {
        println!(
            "Largest of {}, {}, {} is {}.",
            first,
            second,
            third,
            largest(first, second, third)
        );
    }
}
