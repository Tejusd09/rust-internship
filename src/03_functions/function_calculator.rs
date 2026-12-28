fn add(left: f64, right: f64) -> f64 {
    left + right
}

fn subtract(left: f64, right: f64) -> f64 {
    left - right
}

fn multiply(left: f64, right: f64) -> f64 {
    left * right
}

fn divide(left: f64, right: f64) -> f64 {
    left / right
}

fn calculate(left: f64, operator: char, right: f64) {
    let result = match operator {
        '+' => add(left, right),
        '-' => subtract(left, right),
        '*' => multiply(left, right),
        '/' if right != 0.0 => divide(left, right),
        '/' => {
            println!("Cannot divide {} by zero.", left);
            return;
        }
        _ => {
            println!("Unknown operator: {}", operator);
            return;
        }
    };
    println!("{} {} {} = {}", left, operator, right, result);
}

fn main() {
    let left = 20.0;
    let right = 8.0;

    for operator in ['+', '-', '*', '/'] {
        calculate(left, operator, right);
    }

    calculate(left, '/', 0.0);
    calculate(left, '?', right);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn performs_basic_operations() {
        assert_eq!(add(2.0, 3.0), 5.0);
        assert_eq!(subtract(5.0, 3.0), 2.0);
        assert_eq!(multiply(4.0, 2.0), 8.0);
        assert_eq!(divide(9.0, 3.0), 3.0);
    }
}
