fn simple_interest(principal: f64, rate: f64, years: f64) -> f64 {
    principal * rate * years / 100.0
}

fn main() {
    let principal = 10000.0;
    let annual_rate = 7.5;
    let years = 2.0;
    let interest = simple_interest(principal, annual_rate, years);

    println!("Principal: {principal:.2}");
    println!("Annual rate: {annual_rate}%");
    println!("Time in years: {years}");
    println!("Interest: {interest:.2}");
    println!("Total amount: {:.2}", principal + interest);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn calculates_interest() {
        assert_eq!(simple_interest(10000.0, 7.5, 2.0), 1500.0);
    }
}
