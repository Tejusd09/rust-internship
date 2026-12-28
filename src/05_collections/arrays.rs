fn largest(numbers: [i32; 5]) -> i32 {
    let mut biggest = numbers[0];
    for number in numbers {
        if number > biggest {
            biggest = number;
        }
    }
    biggest
}

fn print_grid(grid: [[i32; 3]; 2]) {
    for row in grid {
        println!("{row:?}");
    }
}

fn main() {
    let mut temperatures: [i32; 5] = [22, 25, 19, 28, 24];
    println!("Temperatures: {temperatures:?}");
    println!("Length: {}", temperatures.len());

    println!("First reading: {}", temperatures[0]);
    temperatures[0] = 23;
    println!("After change: {temperatures:?}");

    println!("Largest reading: {}", largest(temperatures));

    match temperatures.get(10) {
        Some(value) => println!("Value at index 10: {value}"),
        None => println!("Index 10 is outside the array"),
    }

    let zeros = [0; 4];
    println!("Filled array: {zeros:?}");

    let colors = ["red", "green", "blue"];
    for (index, color) in colors.iter().enumerate() {
        println!("Color {index}: {color}");
    }

    let grid = [[1, 2, 3], [4, 5, 6]];
    print_grid(grid);
}
