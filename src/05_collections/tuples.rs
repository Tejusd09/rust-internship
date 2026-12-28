fn min_and_max(numbers: &[i32]) -> (i32, i32) {
    let mut minimum = numbers[0];
    let mut maximum = numbers[0];
    for &number in numbers {
        if number < minimum {
            minimum = number;
        }
        if number > maximum {
            maximum = number;
        }
    }
    (minimum, maximum)
}

fn rectangle_area(size: (f64, f64)) -> f64 {
    size.0 * size.1
}

fn main() {
    let person: (&str, u32, bool) = ("Neha", 22, true);

    println!(
        "Name: {}, age: {}, enrolled: {}",
        person.0, person.1, person.2
    );

    let (name, age, enrolled) = person;
    println!("Unpacked: {name}, {age}, {enrolled}");

    let scores = [45, 88, 67, 92, 51];
    let (lowest, highest) = min_and_max(&scores);
    println!("Lowest: {lowest}, highest: {highest}");

    let mut size = (4.0, 2.5);
    println!("Area: {}", rectangle_area(size));
    size.1 = 3.0;
    println!("New area: {}", rectangle_area(size));

    let coordinates = (10, 20);
    println!("Coordinates: {coordinates:?}");
}
