use std::fmt;

enum ValidationError {
    EmptyName,
    InvalidNameCharacters,
    InvalidEmail(String),
    InvalidAge(String),
    AgeOutOfRange(u8),
}

impl fmt::Display for ValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        match self {
            ValidationError::EmptyName => write!(formatter, "name cannot be empty"),
            ValidationError::InvalidNameCharacters => {
                write!(formatter, "name may only contain letters and spaces")
            }
            ValidationError::InvalidEmail(email) => {
                write!(formatter, "'{email}' is not a valid email address")
            }
            ValidationError::InvalidAge(age) => write!(formatter, "'{age}' is not a valid age"),
            ValidationError::AgeOutOfRange(age) => {
                write!(formatter, "age {age} must be between 18 and 65")
            }
        }
    }
}

struct Employee {
    name: String,
    email: String,
    age: u8,
}

fn check_name(input: &str) -> Result<String, ValidationError> {
    let name = input.trim();
    if name.is_empty() {
        return Err(ValidationError::EmptyName);
    }
    if !name
        .chars()
        .all(|character| character.is_alphabetic() || character == ' ')
    {
        return Err(ValidationError::InvalidNameCharacters);
    }
    Ok(String::from(name))
}

fn check_email(input: &str) -> Result<String, ValidationError> {
    let email = input.trim();
    let invalid = || ValidationError::InvalidEmail(String::from(email));

    let (user, domain) = email.split_once('@').ok_or_else(invalid)?;
    let has_valid_domain = domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !domain.contains('@');

    if user.is_empty() || !has_valid_domain || email.contains(char::is_whitespace) {
        return Err(invalid());
    }
    Ok(email.to_lowercase())
}

fn check_age(input: &str) -> Result<u8, ValidationError> {
    let age = input
        .trim()
        .parse::<u8>()
        .map_err(|_| ValidationError::InvalidAge(String::from(input)))?;

    if !(18..=65).contains(&age) {
        return Err(ValidationError::AgeOutOfRange(age));
    }
    Ok(age)
}

fn create_employee(name: &str, email: &str, age: &str) -> Result<Employee, ValidationError> {
    Ok(Employee {
        name: check_name(name)?,
        email: check_email(email)?,
        age: check_age(age)?,
    })
}

fn main() {
    let samples = [
        ("Neha Sharma", "Neha.Sharma@example.com", "24"),
        ("   ", "blank@example.com", "30"),
        ("R2D2", "robot@example.com", "25"),
        ("Arjun Mehta", "arjun.example.com", "28"),
        ("Sara Khan", "sara@example.com", "twenty"),
        ("Leo Park", "leo@example.com", "16"),
    ];

    for (name, email, age) in samples {
        match create_employee(name, email, age) {
            Ok(employee) => println!(
                "Accepted: {} <{}>, age {}",
                employee.name, employee.email, employee.age
            ),
            Err(error) => println!("Rejected: {error}"),
        }
    }
}

#[cfg(test)]
#[test]
fn accepts_valid_employee() {
    let result = create_employee(" Maya Rao ", "Maya@Example.com", "30");
    assert!(result.is_ok());
    if let Ok(employee) = result {
        assert_eq!(employee.name, "Maya Rao");
        assert_eq!(employee.email, "maya@example.com");
        assert_eq!(employee.age, 30);
    }
}

#[cfg(test)]
#[test]
fn rejects_invalid_fields() {
    assert!(matches!(check_name(""), Err(ValidationError::EmptyName)));
    assert!(matches!(
        check_email("maya@example"),
        Err(ValidationError::InvalidEmail(_))
    ));
    assert!(matches!(
        check_age("70"),
        Err(ValidationError::AgeOutOfRange(70))
    ));
}
