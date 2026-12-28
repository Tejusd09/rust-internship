fn count_matching(numbers: &[i32], condition: impl Fn(i32) -> bool) -> usize {
    numbers.iter().filter(|number| condition(**number)).count()
}

fn main() {
    let tax_percent = 10;

    let with_tax = |price: i32| price + price * tax_percent / 100;
    println!("Price with tax: {}", with_tax(200));
    println!("Price with tax: {}", with_tax(50));

    let mut visits = 0;

    let mut record_visit = || {
        visits += 1;
    };
    record_visit();
    record_visit();
    println!("Visits recorded: {}", visits);

    let owner = String::from("Maya");

    let show_owner = move || println!("Owner: {}", owner);
    show_owner();

    let threshold = 10;
    let numbers = [4, 12, 8, 20, 15];
    let above_threshold = count_matching(&numbers, |number| number > threshold);
    println!("{} numbers are above {}.", above_threshold, threshold);
}
