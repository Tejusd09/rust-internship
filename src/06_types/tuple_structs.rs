struct Color(u8, u8, u8);

struct Point(i32, i32);

struct Meters(f64);

struct Kilograms(f64);

fn describe_color(color: &Color) -> String {
    format!("red {}, green {}, blue {}", color.0, color.1, color.2)
}

fn distance_from_origin(point: &Point) -> f64 {
    let Point(x, y) = point;
    let x = f64::from(*x);
    let y = f64::from(*y);
    (x * x + y * y).sqrt()
}

fn describe_parcel(length: &Meters, weight: &Kilograms) -> String {
    format!(
        "Parcel is {:.2} m long and weighs {:.1} kg",
        length.0, weight.0
    )
}

fn main() {
    let orange = Color(255, 165, 0);
    println!("Orange: {}", describe_color(&orange));

    let mut sky = Color(100, 180, 255);
    sky.0 = 135;
    println!("Sky: {}", describe_color(&sky));

    let location = Point(3, 4);
    println!(
        "Point ({}, {}) is {:.1} units from the origin",
        location.0,
        location.1,
        distance_from_origin(&location)
    );

    let Color(red, green, blue) = orange;
    println!("Channels: {red}, {green}, {blue}");

    let length = Meters(0.45);
    let weight = Kilograms(2.5);
    println!("{}", describe_parcel(&length, &weight));
}
