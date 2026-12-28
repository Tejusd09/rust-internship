struct Employee {
    id: u32,
    name: String,
    department: String,
    salary: u32,
}

fn new_employee(id: u32, name: &str, department: &str, salary: u32) -> Employee {
    Employee {
        id,
        name: name.to_string(),
        department: department.to_string(),
        salary,
    }
}

fn print_employee(employee: &Employee) {
    println!(
        "#{} {} | {} | {}",
        employee.id, employee.name, employee.department, employee.salary
    );
}

fn by_department<'a>(employees: &'a [Employee], department: &str) -> Vec<&'a Employee> {
    employees
        .iter()
        .filter(|employee| employee.department == department)
        .collect()
}

fn total_payroll(employees: &[Employee]) -> u32 {
    employees.iter().map(|employee| employee.salary).sum()
}

fn give_raise(employees: &mut [Employee], department: &str, amount: u32) {
    for employee in employees.iter_mut() {
        if employee.department == department {
            employee.salary += amount;
        }
    }
}

fn main() {
    let mut employees = vec![
        new_employee(1, "Priya", "Engineering", 60000),
        new_employee(2, "Rohan", "Sales", 45000),
        new_employee(3, "Ananya", "Engineering", 72000),
        new_employee(4, "Vikram", "Finance", 55000),
    ];

    for employee in &employees {
        print_employee(employee);
    }

    println!("Engineering team:");
    for employee in by_department(&employees, "Engineering") {
        print_employee(employee);
    }

    give_raise(&mut employees, "Sales", 5000);
    println!("Total payroll: {}", total_payroll(&employees));

    employees.sort_by(|a, b| a.name.cmp(&b.name));
    println!("Sorted by name:");
    for employee in &employees {
        print_employee(employee);
    }

    if let Some(top) = employees.iter().max_by_key(|employee| employee.salary) {
        println!("Highest paid: {}", top.name);
    }
}
