fn welcome(name: &str) {
    println!("Welcome, {}!", name);
}

fn describe_student(name: &str, age: u32, course: &str) {
    println!("{} is {} years old and studies {}.", name, age, course);
}

fn repeat_message(message: &str, times: u32) {
    for _ in 0..times {
        println!("{}", message);
    }
}

fn main() {
    welcome("Asha");
    welcome("Ben");

    describe_student("Asha", 20, "Rust");
    describe_student("Ben", 22, "Databases");

    repeat_message("Practice makes progress.", 2);
}
