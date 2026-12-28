use std::collections::BTreeMap;
use std::io::{self, Write};
use std::process;

const ALLOWANCE_RATE: f64 = 0.20;
const TAX_RATE: f64 = 0.10;
const MAX_BASIC_SALARY: f64 = 10_000_000.0;

struct Employee {
    id: u32,
    name: String,
    department: String,
    basic_salary: f64,
}

struct SalarySlip {
    basic: f64,
    allowance: f64,
    gross: f64,
    tax: f64,
    net: f64,
}

impl Employee {
    fn new(id: u32, name: &str, department: &str, basic_salary: f64) -> Self {
        Self {
            id,
            name: name.to_string(),
            department: department.to_string(),
            basic_salary,
        }
    }

    fn salary_slip(&self) -> SalarySlip {
        let basic = self.basic_salary;
        let allowance = basic * ALLOWANCE_RATE;
        let gross = basic + allowance;
        let tax = gross * TAX_RATE;
        let net = gross - tax;

        SalarySlip {
            basic,
            allowance,
            gross,
            tax,
            net,
        }
    }

    fn display(&self) {
        println!(
            "ID {}: {} | {} | Basic salary: {:.2}",
            self.id, self.name, self.department, self.basic_salary
        );
    }
}

impl SalarySlip {
    fn display(&self) {
        println!("  Basic salary: {:.2}", self.basic);
        println!("  Allowance:    {:.2}", self.allowance);
        println!("  Gross salary: {:.2}", self.gross);
        println!("  Tax:          {:.2}", self.tax);
        println!("  Net salary:   {:.2}", self.net);
    }
}

struct Company {
    employees: Vec<Employee>,
}

impl Company {
    fn new() -> Self {
        Self {
            employees: Vec::new(),
        }
    }

    fn find(&self, id: u32) -> Option<&Employee> {
        self.employees.iter().find(|employee| employee.id == id)
    }

    fn register(&mut self, employee: Employee) -> Result<(), &'static str> {
        if self.find(employee.id).is_some() {
            return Err("An employee with that ID already exists.");
        }
        self.employees.push(employee);
        Ok(())
    }

    fn search(&self, query: &str) -> Vec<&Employee> {
        let query = query.to_lowercase();
        self.employees
            .iter()
            .filter(|employee| {
                employee.id.to_string() == query || employee.name.to_lowercase().contains(&query)
            })
            .collect()
    }

    fn update(
        &mut self,
        id: u32,
        name: &str,
        department: &str,
        basic_salary: f64,
    ) -> Result<(), &'static str> {
        match self.employees.iter_mut().find(|employee| employee.id == id) {
            Some(employee) => {
                employee.name = name.to_string();
                employee.department = department.to_string();
                employee.basic_salary = basic_salary;
                Ok(())
            }
            None => Err("No employee found with that ID."),
        }
    }

    fn delete(&mut self, id: u32) -> Option<Employee> {
        let index = self
            .employees
            .iter()
            .position(|employee| employee.id == id)?;
        Some(self.employees.remove(index))
    }

    fn by_department(&self, department: &str) -> Vec<&Employee> {
        let department = department.to_lowercase();
        self.employees
            .iter()
            .filter(|employee| employee.department.to_lowercase() == department)
            .collect()
    }

    fn department_counts(&self) -> BTreeMap<String, usize> {
        let mut counts = BTreeMap::new();
        for employee in &self.employees {
            *counts
                .entry(employee.department.to_lowercase())
                .or_insert(0) += 1;
        }
        counts
    }
}

fn parse_id(text: &str) -> Option<u32> {
    match text.trim().parse::<u32>() {
        Ok(id) if id > 0 => Some(id),
        _ => None,
    }
}

fn parse_salary(text: &str) -> Option<f64> {
    match text.trim().parse::<f64>() {
        Ok(salary) if salary > 0.0 && salary <= MAX_BASIC_SALARY => Some(salary),
        _ => None,
    }
}

fn read_line(prompt: &str) -> String {
    print!("{prompt}");
    let _ = io::stdout().flush();

    let mut input = String::new();
    match io::stdin().read_line(&mut input) {
        Ok(0) => {
            println!("\nNo more input. Goodbye!");
            process::exit(0);
        }
        Ok(_) => input.trim().to_string(),
        Err(_) => {
            println!("\nCould not read input. Goodbye!");
            process::exit(0);
        }
    }
}

fn read_id() -> u32 {
    loop {
        let input = read_line("Enter employee ID: ");
        match parse_id(&input) {
            Some(id) => return id,
            None => println!("Please enter a positive whole number."),
        }
    }
}

fn read_text(prompt: &str) -> String {
    loop {
        let input = read_line(prompt);
        if input.chars().any(char::is_alphabetic) {
            return input;
        }
        println!("Please enter a value that contains letters.");
    }
}

fn read_salary(prompt: &str) -> f64 {
    loop {
        let input = read_line(prompt);
        match parse_salary(&input) {
            Some(salary) => return salary,
            None => println!("Please enter a salary above 0 and up to {MAX_BASIC_SALARY:.0}."),
        }
    }
}

fn register_employee(company: &mut Company) {
    let id = read_id();
    if company.find(id).is_some() {
        println!("An employee with that ID already exists.");
        return;
    }

    let name = read_text("Enter employee name: ");
    let department = read_text("Enter department: ");
    let basic_salary = read_salary("Enter basic salary: ");

    match company.register(Employee::new(id, &name, &department, basic_salary)) {
        Ok(()) => println!("Employee registered."),
        Err(message) => println!("{message}"),
    }
}

fn display_employees(company: &Company) {
    if company.employees.is_empty() {
        println!("No employees have been registered yet.");
        return;
    }
    for employee in &company.employees {
        employee.display();
    }

    println!("Employees per department:");
    for (department, count) in company.department_counts() {
        println!("  {department}: {count}");
    }
}

fn search_employees(company: &Company) {
    let query = read_line("Enter an ID or name to search: ");
    if query.is_empty() {
        println!("Please enter something to search for.");
        return;
    }

    let matches = company.search(&query);
    if matches.is_empty() {
        println!("No matching employees found.");
    }
    for employee in matches {
        employee.display();
    }
}

fn update_employee(company: &mut Company) {
    let id = read_id();
    match company.find(id) {
        Some(employee) => employee.display(),
        None => {
            println!("No employee found with that ID.");
            return;
        }
    }

    let name = read_text("Enter new name: ");
    let department = read_text("Enter new department: ");
    let basic_salary = read_salary("Enter new basic salary: ");

    match company.update(id, &name, &department, basic_salary) {
        Ok(()) => println!("Employee updated."),
        Err(message) => println!("{message}"),
    }
}

fn delete_employee(company: &mut Company) {
    let id = read_id();
    match company.delete(id) {
        Some(employee) => println!("Deleted {}.", employee.name),
        None => println!("No employee found with that ID."),
    }
}

fn show_salary(company: &Company) {
    let id = read_id();
    match company.find(id) {
        Some(employee) => {
            println!("Salary for {}", employee.name);
            employee.salary_slip().display();
        }
        None => println!("No employee found with that ID."),
    }
}

fn filter_by_department(company: &Company) {
    let department = read_text("Enter department: ");
    let matches = company.by_department(&department);
    if matches.is_empty() {
        println!("No employees found in {department}.");
    }
    for employee in matches {
        employee.display();
    }
}

fn print_menu() {
    println!("\nEmployee Management");
    println!("1. Register employee");
    println!("2. Display all employees");
    println!("3. Search employees");
    println!("4. Update employee");
    println!("5. Delete employee");
    println!("6. Calculate salary");
    println!("7. Filter by department");
    println!("8. Exit");
}

fn main() {
    let mut company = Company::new();

    loop {
        print_menu();
        let choice = read_line("Choose an option (1-8): ");

        match choice.as_str() {
            "1" => register_employee(&mut company),
            "2" => display_employees(&company),
            "3" => search_employees(&company),
            "4" => update_employee(&mut company),
            "5" => delete_employee(&mut company),
            "6" => show_salary(&company),
            "7" => filter_by_department(&company),
            "8" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid choice. Please pick a number from 1 to 8."),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gross_and_net_salary_are_calculated() {
        let employee = Employee::new(1, "Ravi Kumar", "Sales", 1000.0);
        let slip = employee.salary_slip();
        assert_eq!(slip.allowance, 200.0);
        assert_eq!(slip.gross, 1200.0);
        assert_eq!(slip.tax, 120.0);
        assert_eq!(slip.net, 1080.0);
    }

    #[test]
    fn employees_can_be_registered_updated_and_deleted() {
        let mut company = Company::new();
        assert!(
            company
                .register(Employee::new(1, "Ravi Kumar", "Sales", 1000.0))
                .is_ok()
        );
        assert!(
            company
                .register(Employee::new(1, "Other", "Sales", 500.0))
                .is_err()
        );
        assert_eq!(company.search("ravi").len(), 1);

        assert!(company.update(1, "Ravi Kumar", "Finance", 1500.0).is_ok());
        assert_eq!(company.by_department("finance").len(), 1);

        assert!(company.delete(1).is_some());
        assert!(company.find(1).is_none());
    }

    #[test]
    fn department_filter_ignores_case() {
        let mut company = Company::new();
        assert!(
            company
                .register(Employee::new(1, "Asha", "IT", 2000.0))
                .is_ok()
        );
        assert!(
            company
                .register(Employee::new(2, "Meera", "it", 2500.0))
                .is_ok()
        );
        assert!(
            company
                .register(Employee::new(3, "John", "HR", 1800.0))
                .is_ok()
        );
        assert_eq!(company.by_department("It").len(), 2);
        assert_eq!(company.department_counts().get("it"), Some(&2));
    }

    #[test]
    fn invalid_salary_is_rejected() {
        assert_eq!(parse_salary("0"), None);
        assert_eq!(parse_salary("-100"), None);
        assert_eq!(parse_salary("abc"), None);
        assert_eq!(parse_salary("2500"), Some(2500.0));
    }
}
