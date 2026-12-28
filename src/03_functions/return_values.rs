fn square(number: i32) -> i32 {
    number * number
}

fn absolute(number: i32) -> i32 {
    if number < 0 {
        return -number;
    }
    number
}

fn divide_with_remainder(dividend: i32, divisor: i32) -> (i32, i32) {
    (dividend / divisor, dividend % divisor)
}

fn rectangle_measurements(width: i32, height: i32) -> (i32, i32) {
    let area = width * height;
    let perimeter = 2 * (width + height);
    (area, perimeter)
}

fn main() {
    let squared = square(6);
    println!("Square of 6: {}", squared);

    println!("Absolute value of -9: {}", absolute(-9));
    println!("Absolute value of 4: {}", absolute(4));

    let (quotient, remainder) = divide_with_remainder(17, 5);
    println!("17 / 5 = {} remainder {}", quotient, remainder);

    let (area, perimeter) = rectangle_measurements(4, 3);
    println!("Rectangle area: {}, perimeter: {}", area, perimeter);
}
