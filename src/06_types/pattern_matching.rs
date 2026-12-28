enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
    Square(f64),
}

struct Book {
    title: String,
    pages: u32,
}

fn grade_for_score(score: u32) -> char {
    match score {
        90..=100 => 'A',
        75..=89 => 'B',
        60..=74 => 'C',
        40..=59 => 'D',
        _ => 'F',
    }
}

fn area_of(shape: &Shape) -> f64 {
    match shape {
        Shape::Circle { radius } => std::f64::consts::PI * radius * radius,
        Shape::Rectangle { width, height } => width * height,
        Shape::Square(side) => side * side,
    }
}

fn main() {
    for score in [95, 82, 67, 45, 20] {
        println!("Score {score} earns grade {}", grade_for_score(score));
    }

    let letter = 'e';
    let letter_kind = match letter {
        'a' | 'e' | 'i' | 'o' | 'u' => "vowel",
        _ => "consonant",
    };
    println!("'{letter}' is a {letter_kind}");

    let shapes = [
        Shape::Circle { radius: 2.0 },
        Shape::Rectangle {
            width: 4.0,
            height: 3.0,
        },
        Shape::Square(5.0),
    ];
    for shape in &shapes {
        println!("Area: {:.2}", area_of(shape));
    }

    if let Shape::Square(side) = &shapes[2] {
        println!("Found a square with side {side}");
    }

    let discount: Option<u32> = Some(15);
    if let Some(percent) = discount {
        println!("Applying a {percent}% discount");
    }

    let mut tasks = vec!["Push changes", "Review code", "Write tests"];
    while let Some(task) = tasks.pop() {
        println!("Next task: {task}");
    }

    let coordinates = (10, 20);
    let (x, y) = coordinates;
    println!("x = {x}, y = {y}");

    let book = Book {
        title: String::from("Learning Rust"),
        pages: 320,
    };
    let Book { title, pages } = book;
    println!("{title} has {pages} pages");

    let temperature = 38;
    match temperature {
        value if value > 35 => println!("{value} degrees is very hot"),
        value => println!("{value} degrees is comfortable"),
    }
}
