use std::io::{self, Write};
use std::process;

const SUBJECTS: [&str; 3] = ["Math", "Science", "English"];
const MAX_MARKS: f64 = 100.0;

struct Student {
    roll_number: u32,
    name: String,
    course: String,
    marks: Vec<f64>,
}

impl Student {
    fn new(roll_number: u32, name: &str, course: &str, marks: Vec<f64>) -> Self {
        Self {
            roll_number,
            name: name.to_string(),
            course: course.to_string(),
            marks,
        }
    }

    fn total_marks(&self) -> f64 {
        self.marks.iter().sum()
    }

    fn percentage(&self) -> f64 {
        if self.marks.is_empty() {
            return 0.0;
        }
        let possible = MAX_MARKS * self.marks.len() as f64;
        self.total_marks() / possible * 100.0
    }

    fn grade(&self) -> &'static str {
        grade_for(self.percentage())
    }

    fn display(&self) {
        println!(
            "Roll {}: {} ({}) - {:.2}% - Grade {}",
            self.roll_number,
            self.name,
            self.course,
            self.percentage(),
            self.grade()
        );
    }
}

fn grade_for(percentage: f64) -> &'static str {
    if percentage >= 90.0 {
        "A+"
    } else if percentage >= 80.0 {
        "A"
    } else if percentage >= 70.0 {
        "B"
    } else if percentage >= 60.0 {
        "C"
    } else if percentage >= 40.0 {
        "D"
    } else {
        "F"
    }
}

struct StudentRecords {
    students: Vec<Student>,
}

impl StudentRecords {
    fn new() -> Self {
        Self {
            students: Vec::new(),
        }
    }

    fn find(&self, roll_number: u32) -> Option<&Student> {
        self.students
            .iter()
            .find(|student| student.roll_number == roll_number)
    }

    fn add(&mut self, student: Student) -> Result<(), &'static str> {
        if self.find(student.roll_number).is_some() {
            return Err("A student with that roll number already exists.");
        }
        self.students.push(student);
        Ok(())
    }

    fn search(&self, query: &str) -> Vec<&Student> {
        let query = query.to_lowercase();
        self.students
            .iter()
            .filter(|student| {
                student.roll_number.to_string() == query
                    || student.name.to_lowercase().contains(&query)
            })
            .collect()
    }

    fn update(
        &mut self,
        roll_number: u32,
        name: &str,
        course: &str,
        marks: Vec<f64>,
    ) -> Result<(), &'static str> {
        match self
            .students
            .iter_mut()
            .find(|student| student.roll_number == roll_number)
        {
            Some(student) => {
                student.name = name.to_string();
                student.course = course.to_string();
                student.marks = marks;
                Ok(())
            }
            None => Err("No student found with that roll number."),
        }
    }

    fn delete(&mut self, roll_number: u32) -> Option<Student> {
        let index = self
            .students
            .iter()
            .position(|student| student.roll_number == roll_number)?;
        Some(self.students.remove(index))
    }
}

fn parse_roll_number(text: &str) -> Option<u32> {
    match text.trim().parse::<u32>() {
        Ok(roll_number) if roll_number > 0 => Some(roll_number),
        _ => None,
    }
}

fn parse_marks(text: &str) -> Option<f64> {
    match text.trim().parse::<f64>() {
        Ok(marks) if (0.0..=MAX_MARKS).contains(&marks) => Some(marks),
        _ => None,
    }
}

fn is_valid_text(text: &str) -> bool {
    text.chars().any(char::is_alphabetic)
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

fn read_roll_number() -> u32 {
    loop {
        let input = read_line("Enter roll number: ");
        match parse_roll_number(&input) {
            Some(roll_number) => return roll_number,
            None => println!("Please enter a positive whole number."),
        }
    }
}

fn read_text(prompt: &str) -> String {
    loop {
        let input = read_line(prompt);
        if is_valid_text(&input) {
            return input;
        }
        println!("Please enter a value that contains letters.");
    }
}

fn read_marks() -> Vec<f64> {
    let mut marks = Vec::new();
    for subject in SUBJECTS {
        let prompt = format!("Enter {subject} marks (0-100): ");
        loop {
            let input = read_line(&prompt);
            match parse_marks(&input) {
                Some(value) => {
                    marks.push(value);
                    break;
                }
                None => println!("Marks must be a number from 0 to 100."),
            }
        }
    }
    marks
}

fn add_student(records: &mut StudentRecords) {
    let roll_number = read_roll_number();
    if records.find(roll_number).is_some() {
        println!("A student with that roll number already exists.");
        return;
    }

    let name = read_text("Enter student name: ");
    let course = read_text("Enter course: ");
    let marks = read_marks();

    match records.add(Student::new(roll_number, &name, &course, marks)) {
        Ok(()) => println!("Student added."),
        Err(message) => println!("{message}"),
    }
}

fn view_students(records: &StudentRecords) {
    if records.students.is_empty() {
        println!("No students have been added yet.");
        return;
    }
    for student in &records.students {
        student.display();
    }
}

fn search_students(records: &StudentRecords) {
    let query = read_line("Enter a roll number or name to search: ");
    if query.is_empty() {
        println!("Please enter something to search for.");
        return;
    }

    let matches = records.search(&query);
    if matches.is_empty() {
        println!("No matching students found.");
    }
    for student in matches {
        student.display();
    }
}

fn update_student(records: &mut StudentRecords) {
    let roll_number = read_roll_number();
    match records.find(roll_number) {
        Some(student) => student.display(),
        None => {
            println!("No student found with that roll number.");
            return;
        }
    }

    let name = read_text("Enter new name: ");
    let course = read_text("Enter new course: ");
    let marks = read_marks();

    match records.update(roll_number, &name, &course, marks) {
        Ok(()) => println!("Student updated."),
        Err(message) => println!("{message}"),
    }
}

fn delete_student(records: &mut StudentRecords) {
    let roll_number = read_roll_number();
    match records.delete(roll_number) {
        Some(student) => println!("Deleted {}.", student.name),
        None => println!("No student found with that roll number."),
    }
}

fn show_result(records: &StudentRecords) {
    let roll_number = read_roll_number();
    match records.find(roll_number) {
        Some(student) => {
            println!("Result for {}", student.name);
            for (subject, marks) in SUBJECTS.iter().zip(&student.marks) {
                println!("  {subject}: {marks}");
            }
            println!("  Total: {}", student.total_marks());
            println!("  Percentage: {:.2}%", student.percentage());
            println!("  Grade: {}", student.grade());
        }
        None => println!("No student found with that roll number."),
    }
}

fn print_menu() {
    println!("\nStudent Management");
    println!("1. Add student");
    println!("2. View all students");
    println!("3. Search students");
    println!("4. Update student");
    println!("5. Delete student");
    println!("6. Show percentage and grade");
    println!("7. Exit");
}

fn main() {
    let mut records = StudentRecords::new();

    loop {
        print_menu();
        let choice = read_line("Choose an option (1-7): ");

        match choice.as_str() {
            "1" => add_student(&mut records),
            "2" => view_students(&records),
            "3" => search_students(&records),
            "4" => update_student(&mut records),
            "5" => delete_student(&mut records),
            "6" => show_result(&records),
            "7" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid choice. Please pick a number from 1 to 7."),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sample_student() -> Student {
        Student::new(1, "Priya Sharma", "Physics", vec![80.0, 90.0, 70.0])
    }

    #[test]
    fn percentage_and_grade_are_calculated() {
        let student = sample_student();
        assert_eq!(student.total_marks(), 240.0);
        assert_eq!(student.percentage(), 80.0);
        assert_eq!(student.grade(), "A");
        assert_eq!(grade_for(95.0), "A+");
        assert_eq!(grade_for(20.0), "F");
    }

    #[test]
    fn records_can_be_added_searched_updated_and_deleted() {
        let mut records = StudentRecords::new();
        assert!(records.add(sample_student()).is_ok());
        assert!(records.add(sample_student()).is_err());
        assert_eq!(records.search("priya").len(), 1);
        assert_eq!(records.search("1").len(), 1);

        assert!(
            records
                .update(1, "Priya S", "Chemistry", vec![50.0, 50.0, 50.0])
                .is_ok()
        );
        assert_eq!(records.find(1).map(Student::grade), Some("D"));

        assert!(records.delete(1).is_some());
        assert!(records.find(1).is_none());
    }

    #[test]
    fn invalid_input_is_rejected() {
        assert_eq!(parse_roll_number("0"), None);
        assert_eq!(parse_marks("101"), None);
        assert_eq!(parse_marks("NaN"), None);
        assert_eq!(parse_marks("75.5"), Some(75.5));
    }
}
