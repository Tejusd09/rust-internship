fn double(number: i32) -> i32 {
    number * 2
}

fn square(number: i32) -> i32 {
    number * number
}

fn apply_twice(number: i32, operation: fn(i32) -> i32) -> i32 {
    operation(operation(number))
}

fn choose_operation(name: &str) -> fn(i32) -> i32 {
    match name {
        "square" => square,
        _ => double,
    }
}

fn make_multiplier(factor: i32) -> impl Fn(i32) -> i32 {
    move |number| number * factor
}

fn main() {
    println!("Double 3 twice: {}", apply_twice(3, double));
    println!("Square 2 twice: {}", apply_twice(2, square));

    let operation = choose_operation("square");
    println!("Chosen operation on 5: {}", operation(5));

    let other_operation = choose_operation("double");
    println!("Other operation on 5: {}", other_operation(5));

    let triple = make_multiplier(3);
    println!("Triple of 4: {}", triple(4));

    let numbers = [1, 2, 3];
    let doubled: Vec<i32> = numbers.iter().map(|number| double(*number)).collect();
    for number in doubled {
        println!("Doubled: {}", number);
    }
}
