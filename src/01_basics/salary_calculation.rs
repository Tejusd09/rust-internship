fn main() {
    let basic_salary = 40000.0;
    let house_rent_allowance = basic_salary * 0.20;
    let travel_allowance = 2000.0;
    let gross_salary = basic_salary + house_rent_allowance + travel_allowance;
    let tax_deduction = gross_salary * 0.10;
    let net_salary = gross_salary - tax_deduction;

    println!("Basic salary: {basic_salary:.2}");
    println!("House rent allowance: {house_rent_allowance:.2}");
    println!("Travel allowance: {travel_allowance:.2}");
    println!("Gross salary: {gross_salary:.2}");
    println!("Tax deduction: {tax_deduction:.2}");
    println!("Net salary: {net_salary:.2}");
}
