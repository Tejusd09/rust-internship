fn gross_salary(base_salary: f64, allowance: f64, bonus: f64) -> f64 {
    base_salary + allowance + bonus
}

fn tax_amount(gross: f64, tax_percent: f64) -> f64 {
    gross * tax_percent / 100.0
}

fn net_salary(gross: f64, tax: f64, other_deductions: f64) -> f64 {
    gross - tax - other_deductions
}

fn print_payslip(employee: &str, base_salary: f64, allowance: f64, bonus: f64) {
    let tax_percent = 10.0;
    let insurance = 150.0;

    let gross = gross_salary(base_salary, allowance, bonus);
    let tax = tax_amount(gross, tax_percent);
    let net = net_salary(gross, tax, insurance);

    println!("Employee: {}", employee);
    println!("  Gross salary: {}", gross);
    println!("  Tax: {}", tax);
    println!("  Insurance: {}", insurance);
    println!("  Net salary: {}", net);
}

fn main() {
    print_payslip("Priya", 4000.0, 500.0, 300.0);
    print_payslip("Leo", 3500.0, 400.0, 0.0);
}
