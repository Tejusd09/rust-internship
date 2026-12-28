struct Student {
    name: String,
    age: u8,
    course: String,
    is_enrolled: bool,
}

struct Employee {
    id: u32,
    name: String,
    department: String,
    salary: f64,
}

fn print_student(student: &Student) {
    println!(
        "Student {} (age {}) studies {} | enrolled: {}",
        student.name, student.age, student.course, student.is_enrolled
    );
}

fn print_employee(employee: &Employee) {
    println!(
        "Employee #{} {} works in {} and earns {:.2}",
        employee.id, employee.name, employee.department, employee.salary
    );
}

fn create_employee(id: u32, name: String, department: String, salary: f64) -> Employee {
    Employee {
        id,
        name,
        department,
        salary,
    }
}

fn main() {
    let first_student = Student {
        name: String::from("Ananya"),
        age: 20,
        course: String::from("Computer Science"),
        is_enrolled: true,
    };
    print_student(&first_student);

    let second_student = Student {
        name: String::from("Rohan"),
        age: 21,
        ..first_student
    };
    print_student(&second_student);

    let mut manager = create_employee(
        101,
        String::from("Priya"),
        String::from("Engineering"),
        65000.0,
    );
    print_employee(&manager);

    manager.salary += 5000.0;
    manager.department = String::from("Platform");
    println!("After promotion:");
    print_employee(&manager);

    let intern = Employee {
        id: 102,
        name: String::from("Kabir"),
        department: String::from("Engineering"),
        salary: 20000.0,
    };
    print_employee(&intern);
}
