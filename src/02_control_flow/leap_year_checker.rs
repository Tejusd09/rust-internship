fn is_leap_year(year: u32) -> bool {
    if year % 400 == 0 {
        true
    } else if year % 100 == 0 {
        false
    } else {
        year % 4 == 0
    }
}

fn main() {
    for year in [2000, 1900, 2024, 2023, 2100] {
        if is_leap_year(year) {
            println!("{} is a leap year.", year);
        } else {
            println!("{} is not a leap year.", year);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_leap_years() {
        assert!(is_leap_year(2000));
        assert!(is_leap_year(2024));
    }

    #[test]
    fn rejects_common_years() {
        assert!(!is_leap_year(1900));
        assert!(!is_leap_year(2023));
    }
}
