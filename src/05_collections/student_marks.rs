struct Student {
    name: String,
    marks: u32,
}

fn add_student(students: &mut Vec<Student>, name: &str, marks: u32) {
    students.push(Student {
        name: name.to_string(),
        marks,
    });
}

fn find_student<'a>(students: &'a [Student], name: &str) -> Option<&'a Student> {
    students.iter().find(|student| student.name == name)
}

fn change_marks(students: &mut [Student], name: &str, new_marks: u32) -> bool {
    for student in students.iter_mut() {
        if student.name == name {
            student.marks = new_marks;
            return true;
        }
    }
    false
}

fn remove_student(students: &mut Vec<Student>, name: &str) {
    students.retain(|student| student.name != name);
}

fn grade(marks: u32) -> char {
    match marks {
        90..=100 => 'A',
        75..=89 => 'B',
        60..=74 => 'C',
        40..=59 => 'D',
        _ => 'F',
    }
}

fn print_students(students: &[Student]) {
    for student in students {
        println!(
            "{}: {} (grade {})",
            student.name,
            student.marks,
            grade(student.marks)
        );
    }
}

fn main() {
    let mut students = Vec::new();
    add_student(&mut students, "Aarav", 82);
    add_student(&mut students, "Diya", 94);
    add_student(&mut students, "Kabir", 58);
    add_student(&mut students, "Isha", 71);
    print_students(&students);

    if change_marks(&mut students, "Kabir", 64) {
        println!("Kabir's marks were changed.");
    }

    match find_student(&students, "Kabir") {
        Some(student) => println!("Found {} with {}", student.name, student.marks),
        None => println!("Student not found"),
    }

    remove_student(&mut students, "Isha");

    students.sort_by_key(|student| std::cmp::Reverse(student.marks));
    println!("Ranked students:");
    print_students(&students);

    let passed = students
        .iter()
        .filter(|student| student.marks >= 40)
        .count();
    println!("{passed} of {} students passed", students.len());
}

#[cfg(test)]
#[test]
fn assigns_grades() {
    assert_eq!(grade(95), 'A');
    assert_eq!(grade(60), 'C');
    assert_eq!(grade(20), 'F');
}

#[cfg(test)]
#[test]
fn changes_existing_student() {
    let mut students = Vec::new();
    add_student(&mut students, "Test", 50);
    assert!(change_marks(&mut students, "Test", 70));
    assert_eq!(students[0].marks, 70);
    assert!(!change_marks(&mut students, "Missing", 10));
}
