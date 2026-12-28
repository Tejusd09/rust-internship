fn greet() {
    println!("Hello from a function!");
}

fn print_divider() {
    println!("--------------------");
}

fn show_welcome() {
    print_divider();
    greet();
    print_divider();
}

fn main() {
    greet();

    greet();

    show_welcome();
}
