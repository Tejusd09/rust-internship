# Rust Notes

## Introduction to Rust

### 1. Topic Name

Introduction to Rust

### 2. Definition

Rust is a compiled, statically typed programming language designed for performance, memory safety and reliable concurrency.

### 3. Purpose

Rust is used to build fast and dependable software. In backend development it helps teams write services that handle many requests while preventing common memory problems at compile time.

### 4. Syntax

```rust
fn main() {
    println!("Hello, world!");
}
```

### 5. Working Explanation

A Rust program starts at the `main` function. The compiler, `rustc`, checks types and ownership rules before producing an executable. Cargo is the build tool that creates projects, manages dependencies and runs programs.

Key features of Rust:

- **Memory safety:** ownership and borrowing rules prevent invalid memory access.
- **Performance:** Rust compiles to native machine code and has no garbage collector.
- **Concurrency:** the type system helps prevent data races between threads.
- **Strong typing:** many mistakes are caught while compiling.
- **Tooling:** Cargo builds, tests and formats projects.

Each example in this repository has its own `main` function and can run independently.

### 6. Practical Implementation

The first program is `src/01_basics/hello_world.rs`. Run it with `cargo run --bin hello_world`.

### 7. Expected Output

`cargo run --bin hello_world`

```text
Hello, world!
Welcome to Rust backend practice.
```

### 8. Applications

- Web servers and REST APIs
- Command-line tools
- Networking services
- Systems software

### 9. Practice Exercises

1. Create a new Cargo project and print your name.
2. Print three lines describing your learning goals.
3. Run `cargo run --bin variables` in this repository.

### 10. Learning Outcomes

- Understand what Rust is and why it is used.
- Know the role of Cargo and the `main` function.
- Run a Rust program from the terminal.

---

## Rust Fundamentals

### 1. Topic Name

Rust Fundamentals

### 2. Definition

Rust fundamentals are the basic building blocks of a program: variables, mutability, constants, data types, type conversion, input, output and comments.

### 3. Purpose

These concepts let a program store information, change it when needed, accept input from a user and present results clearly.

### 4. Syntax

```rust
let name = "Asha";
let mut count = 0;
count += 1;
let count = count * 2; // shadowing
const LIMIT: u32 = 100;
let price: f64 = 99.5;
let whole = price as i32;
println!("{name} has {count} items");
```

### 5. Working Explanation

| Concept | Explanation |
| --- | --- |
| Variables | `let` binds a name to a value. |
| Mutability | Variables are immutable unless declared with `let mut`. |
| Shadowing | A new `let` with the same name creates a new binding and may change the type. |
| Constants | `const` defines a fixed value with an explicit type. |
| Integers | Signed (`i32`, `i64`) and unsigned (`u8`, `u32`, `usize`) whole numbers. |
| Floating point | `f32` and `f64` store decimal numbers. |
| Boolean | `bool` is either `true` or `false`. |
| Character | `char` stores one Unicode character in single quotes. |
| Type casting | `as` converts between numeric types; `From` performs lossless conversions. |
| User input | `std::io::stdin().read_line` reads text, which can be parsed into a number. |
| Formatting | Placeholders such as `{:.2}` and `{:<12}` control precision and alignment. |
| Comments | `//` starts a line comment and `/* */` surrounds a block comment. |

The practical programs apply these ideas to addition, student and employee details, temperature conversion, rectangle area, simple interest, salary calculation and currency conversion.

### 6. Practical Implementation

| Example | Command | Purpose |
| --- | --- | --- |
| `src/01_basics/addition.rs` | `cargo run --bin addition` | Add two numbers and display the result. |
| `src/01_basics/constants.rs` | `cargo run --bin constants` | Define fixed values that stay the same throughout a program. |
| `src/01_basics/currency_conversion.rs` | `cargo run --bin currency_conversion` | Convert an amount using an exchange rate supplied by the user. |
| `src/01_basics/data_types.rs` | `cargo run --bin data_types` | Demonstrate integer, floating-point, boolean and character types. |
| `src/01_basics/employee_details.rs` | `cargo run --bin employee_details` | Store and display an employee's details. |
| `src/01_basics/formatting.rs` | `cargo run --bin formatting` | Format output with placeholders, precision, alignment and padding. |
| `src/01_basics/hello_world.rs` | `cargo run --bin hello_world` | Print a first message and show how comments are written in Rust. |
| `src/01_basics/mutability.rs` | `cargo run --bin mutability` | Show the difference between immutable and mutable variables. |
| `src/01_basics/rectangle_area.rs` | `cargo run --bin rectangle_area` | Calculate the area and perimeter of a rectangle. |
| `src/01_basics/salary_calculation.rs` | `cargo run --bin salary_calculation` | Calculate gross and net salary from basic pay, allowances and deductions. |
| `src/01_basics/shadowing.rs` | `cargo run --bin shadowing` | Reuse a variable name with a new binding, including a change of type. |
| `src/01_basics/simple_interest.rs` | `cargo run --bin simple_interest` | Calculate simple interest from principal, rate and time. |
| `src/01_basics/student_details.rs` | `cargo run --bin student_details` | Store and display a student's details. |
| `src/01_basics/temperature_conversion.rs` | `cargo run --bin temperature_conversion` | Convert temperatures between Celsius and Fahrenheit. |
| `src/01_basics/type_casting.rs` | `cargo run --bin type_casting` | Convert values between numeric types using `as` and `From`. |
| `src/01_basics/user_input.rs` | `cargo run --bin user_input` | Read text and a number from the keyboard. |
| `src/01_basics/variables.rs` | `cargo run --bin variables` | Store and display values using named variables. |

### 7. Expected Output

`cargo run --bin data_types`

```text
Signed integer (i32): -4
Unsigned integer (u32): 120
Large integer (u64): 1400000000
Index (usize): 3
Float (f32): 62.5
Float (f64): 1499.99
Boolean: true
Character: A
```

`cargo run --bin salary_calculation`

```text
Basic salary: 40000.00
House rent allowance: 8000.00
Travel allowance: 2000.00
Gross salary: 50000.00
Tax deduction: 5000.00
Net salary: 45000.00
```

`cargo run --bin user_input` with the inputs `Asha` and `21`:

```text
Hello, Asha! You are 21 years old.
```

`cargo run --bin currency_conversion` with the inputs `10` and `83.5`:

```text
10.00 USD = 835.00 INR
```

### 8. Applications

- Storing configuration values
- Calculating totals and percentages
- Reading user input in command-line programs
- Formatting reports and tables

### 9. Practice Exercises

1. Calculate the area of a circle from a radius.
2. Convert kilometers to miles.
3. Read two numbers from the user and print their product.

### 10. Learning Outcomes

- Declare and use variables and constants.
- Choose suitable data types and convert between them.
- Read input and format output.

---

## Operators

### 1. Topic Name

Operators

### 2. Definition

Operators are symbols that perform calculations, assignments, comparisons and logical or bitwise operations on values.

### 3. Purpose

Operators express the calculations and conditions that programs use to process data and make decisions.

### 4. Syntax

```rust
let sum = 20 + 6;
let mut stock = 100;
stock -= 30;
let passed = 78 >= 40;
let allowed = passed && true;
let flags = 0b001 | 0b010;
let grouped = (2 + 3) * 4;
```

### 5. Working Explanation

| Group | Operators | Use |
| --- | --- | --- |
| Arithmetic | `+ - * / %` | Numeric calculations |
| Assignment | `= += -= *= /= %=` | Store or update a value |
| Comparison | `== != > < >= <=` | Compare values and return a `bool` |
| Logical | `&& \|\| !` | Combine boolean conditions |
| Bitwise | `& \| ^ ! << >>` | Work with individual bits |

Operator precedence decides the order of evaluation. Multiplication and division happen before addition and subtraction, comparisons happen before logical operators, and `&&` is evaluated before `||`. Parentheses make the intended order explicit.

### 6. Practical Implementation

| Example | Command | Purpose |
| --- | --- | --- |
| `src/01_basics/arithmetic.rs` | `cargo run --bin arithmetic` | Perform basic arithmetic on two numbers. |
| `src/01_basics/assignment.rs` | `cargo run --bin assignment` | Update a value using compound assignment operators. |
| `src/01_basics/bitwise.rs` | `cargo run --bin bitwise` | Work with individual bits using permission flags. |
| `src/01_basics/comparison.rs` | `cargo run --bin comparison` | Compare two values and display the boolean results. |
| `src/01_basics/logical.rs` | `cargo run --bin logical` | Combine conditions with AND, OR and NOT. |
| `src/01_basics/operator_precedence.rs` | `cargo run --bin operator_precedence` | Show the order in which operators are evaluated. |

### 7. Expected Output

`cargo run --bin arithmetic`

```text
First number: 20
Second number: 6
Addition: 26
Subtraction: 14
Multiplication: 120
Integer division: 3
Remainder: 2
Decimal division: 3.33
```

`cargo run --bin operator_precedence`

```text
2 + 3 * 4 = 14
(2 + 3) * 4 = 20
20 - 5 - 3 = 12
score + bonus >= 75 && score > 50 = true
true || false && false = true
```

### 8. Applications

- Billing and payroll calculations
- Eligibility checks
- Permission flags
- Input range checks

### 9. Practice Exercises

1. Calculate the remainder when one number is divided by another.
2. Check whether a number lies between 10 and 50 using logical operators.
3. Use bitwise operators to store read and write permissions.

### 10. Learning Outcomes

- Use arithmetic, assignment, comparison, logical and bitwise operators.
- Apply operator precedence and parentheses correctly.

---

## Control Flow

### 1. Topic Name

Control Flow

### 2. Definition

Control flow statements decide which code runs and how many times it runs.

### 3. Purpose

Control flow lets a program make decisions, repeat work and stop or skip steps based on conditions.

### 4. Syntax

```rust
if marks >= 40 {
    println!("Pass");
} else {
    println!("Fail");
}

let label = match marks {
    90..=100 => "Excellent",
    40..=89 => "Pass",
    _ => "Fail",
};

for number in 1..=5 {
    println!("{number}");
}

let mut counter = 0;
while counter < 3 {
    counter += 1;
}

let result = loop {
    counter += 1;
    if counter == 5 {
        break counter;
    }
};
```

### 5. Working Explanation

- `if` runs a block when a condition is true.
- `if-else` chooses between two blocks.
- An else-if ladder checks several conditions in order.
- Nested conditions place one `if` inside another.
- `match` compares a value with patterns, ranges and guards.
- `for` iterates over a range or collection.
- `while` repeats while a condition remains true.
- `loop` repeats until `break` and can return a value.
- `break` exits a loop and `continue` skips to the next iteration.

The practical programs use these tools for number checks, grading, series generation and digit-based calculations.

### 6. Practical Implementation

| Example | Command | Purpose |
| --- | --- | --- |
| `src/02_control_flow/break_continue.rs` | `cargo run --bin break_continue` | Show how continue skips an iteration and break ends a loop early. |
| `src/02_control_flow/even_or_odd.rs` | `cargo run --bin even_or_odd` | Determine whether a number is even or odd using the remainder operator. |
| `src/02_control_flow/factorial.rs` | `cargo run --bin factorial` | Compute the factorial of a number using a loop. |
| `src/02_control_flow/fibonacci.rs` | `cargo run --bin fibonacci` | Generate the first terms of the Fibonacci sequence. |
| `src/02_control_flow/for_loop.rs` | `cargo run --bin for_loop` | Show how for loops iterate over ranges and collections. |
| `src/02_control_flow/grade_calculator.rs` | `cargo run --bin grade_calculator` | Convert a numeric score into a letter grade. |
| `src/02_control_flow/if_else.rs` | `cargo run --bin if_else` | Show how to make decisions with if, if-else, and an else-if ladder. |
| `src/02_control_flow/largest_of_three.rs` | `cargo run --bin largest_of_three` | Find the largest of three numbers using comparisons. |
| `src/02_control_flow/leap_year_checker.rs` | `cargo run --bin leap_year_checker` | Check whether a given year is a leap year. |
| `src/02_control_flow/loop_statement.rs` | `cargo run --bin loop_statement` | Show how a loop expression can return a value through break. |
| `src/02_control_flow/match_statement.rs` | `cargo run --bin match_statement` | Show how a match expression selects a result using ranges, alternatives, and guards. |
| `src/02_control_flow/multiplication_table.rs` | `cargo run --bin multiplication_table` | Print the multiplication table for a chosen number. |
| `src/02_control_flow/nested_conditions.rs` | `cargo run --bin nested_conditions` | Show how to place one if-else inside another to handle layered decisions. |
| `src/02_control_flow/palindrome_checker.rs` | `cargo run --bin palindrome_checker` | Check whether numbers and words read the same forwards and backwards. |
| `src/02_control_flow/positive_negative_zero.rs` | `cargo run --bin positive_negative_zero` | Classify a number as positive, negative, or zero. |
| `src/02_control_flow/prime_checker.rs` | `cargo run --bin prime_checker` | Check whether a number is prime by testing possible divisors. |
| `src/02_control_flow/reverse_number.rs` | `cargo run --bin reverse_number` | Reverse the digits of an integer using a loop. |
| `src/02_control_flow/sum_of_digits.rs` | `cargo run --bin sum_of_digits` | Add together all the digits of an integer. |
| `src/02_control_flow/while_loop.rs` | `cargo run --bin while_loop` | Show how a while loop repeats work as long as a condition stays true. |

### 7. Expected Output

`cargo run --bin if_else`

```text
Your cart has 3 items.
Regular price applied.
35 degrees is hot.
24 degrees is warm.
12 degrees is cool.
-2 degrees is cold.
```

`cargo run --bin fibonacci`

```text
First 10 Fibonacci numbers:
0 1 1 2 3 5 8 13 21 34
```

`cargo run --bin palindrome_checker`

```text
121 is a palindrome.
1221 is a palindrome.
123 is not a palindrome.
level is a palindrome.
Racecar is a palindrome.
rust is not a palindrome.
```

### 8. Applications

- Grading and scoring systems
- Menu selection
- Searching through data
- Validation rules

### 9. Practice Exercises

1. Print all even numbers from 1 to 50.
2. Find the factorial of a number using a `while` loop.
3. Use `match` to convert a month number into a month name.

### 10. Learning Outcomes

- Write conditional logic with `if` and `match`.
- Use `for`, `while` and `loop` appropriately.
- Solve common logic problems with loops.

---

## Functions

### 1. Topic Name

Functions

### 2. Definition

A function is a named, reusable block of code that can accept parameters and return a value.

### 3. Purpose

Functions divide a program into smaller parts, reduce repetition and make logic easier to read and test.

### 4. Syntax

```rust
fn add(first: i32, second: i32) -> i32 {
    first + second
}

let double = |value: i32| value * 2;

fn apply(value: i32, operation: fn(i32) -> i32) -> i32 {
    operation(value)
}
```

### 5. Working Explanation

- A function is declared with `fn` and called by its name followed by parentheses.
- Parameters are the names in the declaration; arguments are the values passed in.
- The return type follows `->`. The last expression without a semicolon is returned.
- A statement performs an action. An expression produces a value.
- A closure is an anonymous function that can capture values from its surroundings.
- A higher-order function accepts another function as an argument or returns one.

### 6. Practical Implementation

| Example | Command | Purpose |
| --- | --- | --- |
| `src/03_functions/basic_functions.rs` | `cargo run --bin functions` | Show how to declare a function and call it. |
| `src/03_functions/closures.rs` | `cargo run --bin closures` | Show how closures capture and use variables from their surrounding scope. |
| `src/03_functions/discount_calculator.rs` | `cargo run --bin discount_calculator` | Calculate the discount amount and final price of a purchase. |
| `src/03_functions/expressions.rs` | `cargo run --bin expressions` | Explain the difference between statements and expressions in Rust. |
| `src/03_functions/function_calculator.rs` | `cargo run --bin function_calculator` | Build a simple calculator where each arithmetic operation has its own function. |
| `src/03_functions/higher_order.rs` | `cargo run --bin higher_order` | Show how functions can take other functions as arguments and return functions. |
| `src/03_functions/maximum_finder.rs` | `cargo run --bin maximum_finder` | Find the maximum value in a collection of numbers. |
| `src/03_functions/parameters.rs` | `cargo run --bin parameters` | Show how functions receive arguments through one or more parameters. |
| `src/03_functions/percentage_calculator.rs` | `cargo run --bin percentage_calculator` | Calculate percentages, percentage amounts, and percentage change. |
| `src/03_functions/return_values.rs` | `cargo run --bin return_values` | Show how functions return single values and tuples. |
| `src/03_functions/salary_calculator.rs` | `cargo run --bin salary_calculator` | Calculate gross salary, deductions, and net salary for an employee. |

### 7. Expected Output

`cargo run --bin functions`

```text
Hello from a function!
Hello from a function!
--------------------
Hello from a function!
--------------------
```

`cargo run --bin function_calculator`

```text
20 + 8 = 28
20 - 8 = 12
20 * 8 = 160
20 / 8 = 2.5
Cannot divide 20 by zero.
Unknown operator: ?
```

`cargo run --bin closures`

```text
Price with tax: 220
Price with tax: 55
Visits recorded: 2
Owner: Maya
3 numbers are above 10.
```

### 8. Applications

- Reusable calculation logic
- Validation helpers
- Callbacks for filtering and transforming data
- Request handlers in web servers

### 9. Practice Exercises

1. Write a function that returns the square of a number.
2. Write a function that returns both the minimum and maximum of two numbers.
3. Pass a closure to a higher-order function that applies a discount.

### 10. Learning Outcomes

- Declare and call functions with parameters and return values.
- Distinguish statements from expressions.
- Use closures and higher-order functions.

---

## Ownership, Borrowing and Lifetimes

### 1. Topic Name

Ownership, Borrowing and Lifetimes

### 2. Definition

Ownership is Rust's system for managing memory. Each value has one owner, and references allow temporary access to that value.

### 3. Purpose

Ownership gives memory safety without a garbage collector and makes it clear which part of a program is responsible for data.

### 4. Syntax

```rust
let original = String::from("Rust");
let moved = original;            // ownership moves
let copy = moved.clone();        // independent copy
let view = &moved;               // immutable borrow
let mut text = String::from("Hi");
let editor = &mut text;          // mutable borrow
editor.push_str("!");
let slice = &text[0..2];

fn longest<'a>(first: &'a str, second: &'a str) -> &'a str {
    if first.len() > second.len() { first } else { second }
}
```

### 5. Working Explanation

**Stack and heap.** Fixed-size values such as integers are stored on the stack. Growable data such as the contents of a `String` is stored on the heap.

**Ownership rules.** Each value has an owner, there is one owner at a time, and the value is dropped when the owner goes out of scope.

**Scope.** A variable exists inside the block where it is declared.

**Move semantics.** Assigning or passing a heap-backed value transfers ownership to the new binding.

**Copy and Clone.** Types that implement `Copy`, such as integers, are duplicated automatically. `clone()` creates an explicit independent copy.

**Borrowing.** `&value` creates an immutable reference. `&mut value` creates a mutable reference. At one time there can be many immutable references or one mutable reference.

**Slices.** `&str` and `&[T]` refer to part of a string or array without copying it.

**Lifetimes.** Lifetime annotations such as `'a` describe how references relate to each other so that every reference stays valid.

### 6. Practical Implementation

| Example | Command | Purpose |
| --- | --- | --- |
| `src/04_ownership/borrowing.rs` | `cargo run --bin borrowing` | Demonstrate how immutable references let code read a value without taking ownership. |
| `src/04_ownership/clone_copy.rs` | `cargo run --bin clone_copy` | Compare the automatic Copy trait with the explicit Clone trait. |
| `src/04_ownership/lifetimes.rs` | `cargo run --bin lifetimes` | Demonstrate lifetime annotations on functions and on a struct that holds a reference. |
| `src/04_ownership/move_semantics.rs` | `cargo run --bin move_semantics` | Show how ownership moves between variables and functions and how it can be returned. |
| `src/04_ownership/mutable_borrowing.rs` | `cargo run --bin mutable_borrowing` | Show how mutable references change a value that another variable owns. |
| `src/04_ownership/ownership_basics.rs` | `cargo run --bin ownership_basics` | Introduce the stack, the heap, Rust's ownership rules, and variable scope. |
| `src/04_ownership/slices.rs` | `cargo run --bin slices` | Explain string slices and array slices as views into part of a collection. |

### 7. Expected Output

`cargo run --bin ownership_basics`

```text
Stack values: age = 21, is_intern = true
Heap-backed value: Hello, Asha!
Length: 12, capacity: 16
Grown String: Pune, India
Inside the inner scope: I only exist inside this block
The inner scope has ended.
Rust's ownership rules:
1. Each value has an owner.
2. There can be only one owner at a time.
3. When the owner goes out of scope, the value is dropped.
```

`cargo run --bin slices`

```text
Sentence: Learning Rust slices
First word: Learning
Middle word: Rust
Last word: slices
First word of a literal: Hello
Middle slice: [20, 30, 40]
Sum of middle slice: 90
Sum of whole array: 150
Sum of vector slice: 9
```

`cargo run --bin lifetimes`

```text
Longest word: elephant
Announcement:
Lifetimes keep references valid.
Opening: Rust is fast
Highlighted content: Rust is fast
```

### 8. Applications

- Passing data to functions without copying
- Safely updating shared records
- Processing parts of strings and arrays
- Designing APIs that clearly state ownership

### 9. Practice Exercises

1. Write a function that borrows a `String` and returns its length.
2. Write a function that takes `&mut Vec<i32>` and adds a value.
3. Return the first word of a sentence as a string slice.

### 10. Learning Outcomes

- Explain ownership, moves, Copy and Clone.
- Use immutable and mutable references correctly.
- Work with slices and lifetime annotations.

---

## Collections

### 1. Topic Name

Collections

### 2. Definition

Collections store multiple values in one data structure. Rust provides arrays, tuples, vectors, strings and hash maps.

### 3. Purpose

Collections organize groups of related data so programs can store, search, sort and transform records.

### 4. Syntax

```rust
let fixed = [1, 2, 3];
let pair = ("Asha", 21);
let mut numbers = vec![5, 2, 9];
numbers.push(7);
numbers.sort();
let mut name = String::from("Rust");
name.push_str(" language");

use std::collections::HashMap;
let mut stock = HashMap::new();
stock.insert("pen", 10);

let total = numbers.iter().filter(|n| **n > 3).map(|n| n * 2).fold(0, |sum, n| sum + n);
```

### 5. Working Explanation

| Collection | Description |
| --- | --- |
| Array | Fixed-length list of values of one type |
| Tuple | Fixed group of values that may have different types |
| Vector | Growable list of values of one type |
| String | Growable UTF-8 text |
| HashMap | Key-value storage |

String manipulation includes trimming, changing case, replacing, splitting and joining text.

Iterators process a sequence one item at a time. `filter` keeps matching items, `map` transforms each item, and `fold` combines items into one result. Searching uses methods such as `contains`, `position` and `binary_search`. Sorting uses `sort` and `sort_by`.

### 6. Practical Implementation

| Example | Command | Purpose |
| --- | --- | --- |
| `src/05_collections/arrays.rs` | `cargo run --bin arrays` | Show how to create, access, modify, and loop over fixed-size arrays. |
| `src/05_collections/average_marks.rs` | `cargo run --bin average_marks` | Calculate average marks for students and identify those above the class average. |
| `src/05_collections/duplicate_removal.rs` | `cargo run --bin duplicate_removal` | Remove repeated values from a list while keeping either sorted or original order. |
| `src/05_collections/employee_list.rs` | `cargo run --bin employee_list` | Store employees in a vector and filter, sort, and summarize them. |
| `src/05_collections/hashmaps.rs` | `cargo run --bin hashmaps` | Show how to store, look up, change, and remove key-value pairs in a HashMap. |
| `src/05_collections/iterators.rs` | `cargo run --bin iterators` | Introduce iterator adapters and consumers such as iter, filter, map, fold, sum, and collect. |
| `src/05_collections/number_filtering.rs` | `cargo run --bin number_filtering` | Select numbers from a list using conditions such as parity, range, and sign. |
| `src/05_collections/product_inventory.rs` | `cargo run --bin product_inventory` | Track product stock in a HashMap and handle restocking and sales. |
| `src/05_collections/strings.rs` | `cargo run --bin strings` | Explain the difference between String and &str and show common string operations. |
| `src/05_collections/student_marks.rs` | `cargo run --bin student_marks` | Manage student marks with operations to add, change, search, and rank records. |
| `src/05_collections/tuples.rs` | `cargo run --bin tuples` | Show how tuples group values of different types and how to unpack them. |
| `src/05_collections/vectors.rs` | `cargo run --bin vectors` | Demonstrate growable vectors along with searching and sorting their elements. |
| `src/05_collections/word_frequency.rs` | `cargo run --bin word_frequency` | Count how often each word appears in a piece of text using a HashMap. |

### 7. Expected Output

`cargo run --bin vectors`

```text
Numbers: [42, 25, 7, 19, 3]
Removed with pop: Some(3)
Now: [42, 25, 7, 19, 11], length 5
Element at index 2: 7
Contains 19: true
19 is at index 3
Ascending: [7, 11, 19, 25, 42]
Descending: [42, 25, 19, 11, 7]
Binary search found 25 at index 3
Sorted fruits: ["apple", "mango", "pear"]
```

`cargo run --bin iterators`

```text
Numbers: [1, 2, 3, 4, 5, 6]
1 2 3 4 5 6 
Doubled: [2, 4, 6, 8, 10, 12]
Above three: [4, 5, 6]
Even squares: [4, 16, 36]
Sum: 21
Sum of squares: 91
Word lengths: [4, 8, 3]
Longest word: iterator
```

`cargo run --bin word_frequency`

```text
Text: Rust is fast, and Rust is safe. Learning Rust is fun!
is: 3
rust: 3
and: 1
fast: 1
fun: 1
learning: 1
safe: 1
Unique words: 7
Most frequent: is (3)
```

### 8. Applications

- Managing lists of students or employees
- Tracking product inventory
- Counting occurrences
- Summarizing numeric data

### 9. Practice Exercises

1. Store five product prices in a vector and print the total.
2. Count how many times each letter appears in a word.
3. Filter a list of names to those longer than four characters.

### 10. Learning Outcomes

- Choose an appropriate collection.
- Search, sort, filter and transform data.
- Use iterators for concise data processing.

---

## Structs, Enums, Traits and Generics

### 1. Topic Name

Structs, Enums, Traits and Generics

### 2. Definition

Structs group related fields, enums represent a fixed set of variants, traits define shared behavior and generics let code work with many types.

### 3. Purpose

Custom types model real-world data clearly and allow reusable, type-safe behavior.

### 4. Syntax

```rust
struct Student {
    name: String,
    marks: u32,
}

struct Point(i32, i32);

enum OrderStatus {
    Pending,
    Shipped(String),
}

impl Student {
    fn new(name: &str) -> Self {
        Student { name: name.to_string(), marks: 0 }
    }
    fn passed(&self) -> bool {
        self.marks >= 40
    }
}

trait Notification {
    fn send(&self, message: &str);
}

struct Container<T> {
    value: T,
}

fn largest<T: PartialOrd + Copy>(items: &[T]) -> T {
    items[0]
}
```

### 5. Working Explanation

- A struct is declared with named fields and initialized with values for each field.
- A tuple struct has unnamed fields accessed by position.
- An `impl` block holds methods, which take `self`, and associated functions such as `new`.
- An enum lists variants, and each variant can carry its own data.
- Pattern matching with `match`, `if let` and `while let` inspects values and extracts data.
- A trait declares behavior that different types implement.
- Generics use type parameters such as `T`. Trait bounds require that `T` supports certain behavior.

The examples model a student, employee, bank account, product, order status, payment method, notification trait and generic data container.

### 6. Practical Implementation

| Example | Command | Purpose |
| --- | --- | --- |
| `src/06_types/enums.rs` | `cargo run --bin enums` | Show how enums represent a fixed set of choices and carry data with each choice. |
| `src/06_types/generics.rs` | `cargo run --bin generics` | Show how generic functions and structs work with many types under trait bounds. |
| `src/06_types/methods.rs` | `cargo run --bin methods` | Show how an impl block adds methods and associated functions to a BankAccount struct. |
| `src/06_types/pattern_matching.rs` | `cargo run --bin pattern_matching` | Show how to inspect and unpack values with match, if let, while let, and destructuring. |
| `src/06_types/product_catalog.rs` | `cargo run --bin product_catalog` | Model a store product with methods for pricing, stock, and display. |
| `src/06_types/structs.rs` | `cargo run --bin structs` | Show how to declare structs and initialize them with named fields. |
| `src/06_types/traits.rs` | `cargo run --bin traits` | Show how a trait defines shared behavior that different types can implement. |
| `src/06_types/tuple_structs.rs` | `cargo run --bin tuple_structs` | Show how tuple structs give a name to a group of positional values. |

### 7. Expected Output

`cargo run --bin structs`

```text
Student Ananya (age 20) studies Computer Science | enrolled: true
Student Rohan (age 21) studies Computer Science | enrolled: true
Employee #101 Priya works in Engineering and earns 65000.00
After promotion:
Employee #101 Priya works in Platform and earns 70000.00
Employee #102 Kabir works in Engineering and earns 20000.00
```

`cargo run --bin enums`

```text
Order status: Waiting to be shipped
Order status: Shipped with tracking code TRK-4821
Order status: Delivered to Meera
Order status: Cancelled because the item was out of stock
Payment method: Cash on delivery
Payment method: Card ending in 4242
Payment method: QuickPay wallet with 750.00 available
```

`cargo run --bin traits`

```text
Notification for asha@example.com with normal priority
Email to asha@example.com [Welcome]: Your account is ready.
Notification for +1-555-0100 with high priority
SMS to +1-555-0100: Your account is ready.
```

`cargo run --bin generics`

```text
Largest integer: 45
Largest decimal: 9.75
Largest character: u
Scores (3 items):
  - 88
  - 92
  - 76
Languages (2 items):
  - Rust
  - Python
Pair: (Version, 2024)
```

### 8. Applications

- Domain models in backend services
- Status and state representation
- Pluggable notification or payment providers
- Reusable containers and API responses

### 9. Practice Exercises

1. Create a `Book` struct with a method that prints its details.
2. Create a `TrafficLight` enum and match on its variants.
3. Write a generic function that prints any value implementing `Display`.

### 10. Learning Outcomes

- Model data with structs and enums.
- Add behavior with methods and traits.
- Write generic functions and structures with trait bounds.

---

## Error Handling

### 1. Topic Name

Error Handling

### 2. Definition

Rust represents missing values with `Option<T>` and operations that can fail with `Result<T, E>`.

### 3. Purpose

Explicit error handling makes programs reliable by requiring callers to handle missing data and failed operations.

### 4. Syntax

```rust
let found: Option<i32> = Some(10);
let missing: Option<i32> = None;

fn divide(a: f64, b: f64) -> Result<f64, String> {
    if b == 0.0 {
        Err("cannot divide by zero".to_string())
    } else {
        Ok(a / b)
    }
}

fn parse_and_divide(text: &str) -> Result<f64, String> {
    let value: f64 = text.parse().map_err(|_| "invalid number".to_string())?;
    divide(value, 2.0)
}
```

### 5. Working Explanation

- `Option<T>` is either `Some(value)` or `None`.
- `Result<T, E>` is either `Ok(value)` or `Err(error)`.
- `match` handles each possible outcome.
- The `?` operator returns early with the error when an operation fails.
- Custom error types describe application-specific failures.
- Input validation checks user data before it is used.
- Safe division returns a `Result` instead of dividing by zero.
- `parse` converts text into numbers and reports invalid input.

### 6. Practical Implementation

| Example | Command | Purpose |
| --- | --- | --- |
| `src/07_errors/custom_errors.rs` | `cargo run --bin custom_errors` | Show how a custom error enum with Display describes each kind of failure clearly. |
| `src/07_errors/error_propagation.rs` | `cargo run --bin error_propagation` | Show how the question mark operator passes errors up to the caller. |
| `src/07_errors/input_validation.rs` | `cargo run --bin input_validation` | Show how Result can be used to check an employee's name, email, and age. |
| `src/07_errors/option_type.rs` | `cargo run --bin option_type` | Show how Option represents a value that may be present or absent. |
| `src/07_errors/result_type.rs` | `cargo run --bin result_type` | Show how Result represents an operation that can succeed with Ok or fail with Err. |

### 7. Expected Output

`cargo run --bin result_type`

```text
20 / 4 = 5
9 / 0 failed: cannot divide by zero
15 / 3 = 5
Parsed quantity: 42
Parsed quantity: 7
Parse error: 'twelve' is not a valid quantity (invalid digit found in string)
Parse error: '-3' is not a valid quantity (invalid digit found in string)
Retries: 3
```

`cargo run --bin custom_errors`

```text
Withdrew 200. Remaining balance: 300
Could not withdraw 0: withdrawal amount must be greater than zero
Could not withdraw 800: requested 800, but only 500 is available
  You need 300 more.
Could not withdraw 1500: withdrawal exceeds the limit of 1000
```

`cargo run --bin input_validation`

```text
Accepted: Neha Sharma <neha.sharma@example.com>, age 24
Rejected: name cannot be empty
Rejected: name may only contain letters and spaces
Rejected: 'arjun.example.com' is not a valid email address
Rejected: 'twenty' is not a valid age
Rejected: age 16 must be between 18 and 65
```

### 8. Applications

- Validating API request bodies
- Parsing configuration and user input
- Reporting business rule failures
- Handling missing database records

### 9. Practice Exercises

1. Write a function that returns `Option<usize>` for the index of a value.
2. Parse a string into a positive integer and return a `Result`.
3. Create a custom error enum for an order quantity check.

### 10. Learning Outcomes

- Use `Option` and `Result` to express outcomes.
- Propagate errors with `?`.
- Define custom errors and validate input.

---

## File Handling

### 1. Topic Name

File Handling

### 2. Definition

File handling is the process of creating, reading, writing and appending files from a program.

### 3. Purpose

Files allow a program to keep data after it finishes and to exchange information with other programs.

### 4. Syntax

```rust
use std::fs::{self, OpenOptions};
use std::io::Write;

fs::write("notes.txt", "First line\n")?;
let content = fs::read_to_string("notes.txt")?;

let mut file = OpenOptions::new().append(true).open("notes.txt")?;
writeln!(file, "Second line")?;

let exists = std::path::Path::new("notes.txt").exists();
```

### 5. Working Explanation

- `File::create` creates a new file.
- `fs::read_to_string` reads a whole text file, and `BufRead::lines` reads it line by line.
- `fs::write` replaces the contents of a file.
- `OpenOptions` with `append(true)` adds content to the end.
- `Path::exists` checks whether a file is present.
- Structured data can be stored as CSV lines and parsed back into structs.

All examples write only inside the project-local `sample_files` folder.

### 6. Practical Implementation

| Example | Command | Purpose |
| --- | --- | --- |
| `src/08_files/append_file.rs` | `cargo run --bin append_file` | Show how to add new lines to the end of a file with OpenOptions. |
| `src/08_files/create_file.rs` | `cargo run --bin create_file` | Show how to create a new file and check whether it exists. |
| `src/08_files/read_file.rs` | `cargo run --bin read_file` | Show how to read an entire text file at once and how to read it line by line. |
| `src/08_files/write_file.rs` | `cargo run --bin write_file` | Show how to write and overwrite text files and store structured data as CSV lines. |

### 7. Expected Output

`cargo run --bin read_file`

```text
Found the sample file.
Whole file:
Learn ownership
Practice borrowing
Build a small project
Line by line:
1. Learn ownership
2. Practice borrowing
3. Build a small project
```

`cargo run --bin write_file`

```text
File content: This is the first version.
Overwriting the file...
File content: This is the second version.
Saved 3 books as CSV lines.
The Hobbit by J. R. R. Tolkien (310 pages)
Dune by Frank Herbert (412 pages)
Emma by Jane Austen (474 pages)
```

`cargo run --bin append_file`

```text
Appended: Milk
Appended: Bread
Appended: Apples
Final content:
Shopping list:
Milk
Bread
Apples
```

### 8. Applications

- Saving application records
- Reading configuration files
- Exporting reports
- Keeping simple logs

### 9. Practice Exercises

1. Write a list of names to a file and read them back.
2. Append a new entry to an existing file.
3. Store product records as CSV lines and load them into structs.

### 10. Learning Outcomes

- Create, read, write and append files.
- Check whether a file exists.
- Store and load structured text data.

---

## Modules, Packages and Cargo

### 1. Topic Name

Modules, Packages and Cargo

### 2. Definition

A Cargo package is a project described by `Cargo.toml`. Modules organize the code inside a crate into named, scoped units.

### 3. Purpose

Modules and packages keep larger programs organized, control visibility and make it easy to reuse external libraries.

### 4. Syntax

```rust
mod models;
pub mod storage;
use std::collections::HashMap;

pub fn public_function() {}
fn private_function() {}
```

### 5. Working Explanation

**Cargo project structure.** `Cargo.toml` sits at the root and the Rust source files are kept in `src/`.

**Cargo.toml.** Lists package information, dependencies and binary targets.

**Cargo.lock.** Records the exact dependency versions used so builds are repeatable.

**Modules and submodules.** `mod models;` loads `models.rs`. A module can also live in a folder with a `mod.rs` file, and modules declared inside another module are submodules.

**Visibility.** Items are private by default. `pub` makes an item available outside its module. `src/13_projects/task_api/models.rs` keeps `ErrorResponse` private and exposes `success` with `pub`.

**use.** Brings a path into scope so it can be referenced by a shorter name.

**External crates and dependencies.** Dependencies are declared in `Cargo.toml`. `cargo add` adds a crate and `cargo update` refreshes versions within the allowed range.

**Binary targets.** Each example is registered as a `[[bin]]` target, so it can be run with `cargo run --bin <name>`.

### 6. Practical Implementation

| File | Role |
| --- | --- |
| `Cargo.toml` | Package manifest, dependencies and binary targets |
| `Cargo.lock` | Locked dependency versions |
| `src/13_projects/task_api/main.rs` | Uses `models`, `storage` and `handlers` modules |

### 7. Expected Output

`cargo run --bin hello_world`

```text
Hello, world!
Welcome to Rust backend practice.
```

### 8. Applications

- Splitting a backend into routes, handlers and models
- Reusing third-party libraries
- Hiding internal implementation details
- Maintaining repeatable builds

### 9. Practice Exercises

1. Create a module with one public and one private function.
2. Add a dependency with `cargo add`.
3. Move a struct into its own module file and import it with `use`.

### 10. Learning Outcomes

- Understand Cargo project layout and dependency files.
- Organize code with modules and submodules.
- Control visibility with `pub` and import items with `use`.

---

## Concurrency and Asynchronous Programming

### 1. Topic Name

Concurrency and Asynchronous Programming

### 2. Definition

Concurrency runs multiple tasks in overlapping fashion. Asynchronous programming lets a task pause while waiting so other tasks can make progress.

### 3. Purpose

Backend services handle many requests at once. Threads and async tasks allow work to proceed without blocking the whole program.

### 4. Syntax

```rust
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

let handle = thread::spawn(|| 42);
let value = handle.join().unwrap();

let (sender, receiver) = mpsc::channel();
sender.send("hello").unwrap();

let counter = Arc::new(Mutex::new(0));

async fn load_user() -> String {
    String::from("Asha")
}

// Inside an async context:
// let user = load_user().await;
// let task = tokio::spawn(load_user());
```

### 5. Working Explanation

**Synchronous programming** runs one step after another. The caller waits until each step finishes.

**Asynchronous programming** uses `async` functions that return futures. `.await` waits for a future while allowing the runtime to run other work.

- `thread::spawn` starts a new thread and `join` waits for it.
- Channels pass messages from senders to a receiver.
- `Arc<Mutex<T>>` shares mutable state safely across threads.
- The Tokio runtime drives async tasks.
- `tokio::spawn` starts an independent async task and `tokio::join!` runs futures together.

### 6. Practical Implementation

| Example | Command | Purpose |
| --- | --- | --- |
| `src/09_concurrency/async_basics.rs` | `cargo run --bin async_basics` | Compare a synchronous function with async functions and run them on a Tokio runtime. |
| `src/09_concurrency/channels.rs` | `cargo run --bin channels` | Show how several producer threads can send messages to one receiver through an mpsc channel. |
| `src/09_concurrency/mutex.rs` | `cargo run --bin mutex` | Show how Arc and Mutex let several threads safely share and change the same state. |
| `src/09_concurrency/threads.rs` | `cargo run --bin threads` | Show how to start threads with spawn and wait for their results with join. |
| `src/09_concurrency/tokio_tasks.rs` | `cargo run --bin tokio_tasks` | Show how to run async work concurrently with tokio::spawn and tokio::join!. |

### 7. Expected Output

`cargo run --bin threads`

```text
Hello from a worker thread!
Sum from 1 to 10 is 55
Sum from 1 to 100 is 5050
Sum from 1 to 1000 is 500500
All threads have finished.
```

`cargo run --bin mutex`

```text
Deposits made: 20
Final balance: 200
```

`cargo run --bin async_basics`

```text
Sync: fetching user 1
Sync result: User 1
The future is created, but its body has not run yet.
Async: fetching user 2
Async result: User 2
Async: fetching user 3
Async: fetching score for user 3
User 3 has a score of 30
```

`cargo run --bin tokio_tasks`

```text
Running with tokio::join!:
Soup: step 1 of 2
Salad: step 1 of 2
Salad: step 2 of 2
Soup: step 2 of 2
Soup is ready
Salad is ready
Running with tokio::spawn:
Table 1 has 2 orders
Table 2 has 4 orders
Table 3 has 6 orders
Total orders: 12
```

The order of messages from concurrent tasks may vary between runs.

### 8. Applications

- Handling many HTTP requests
- Running background jobs
- Sharing application state
- Calling several services concurrently

### 9. Practice Exercises

1. Spawn three threads that each print a message and join them.
2. Send numbers from a worker thread through a channel.
3. Run two async functions together with `tokio::join!`.

### 10. Learning Outcomes

- Create and join threads.
- Share data with channels and mutexes.
- Write async functions and run them on Tokio.

---

## JSON Serialization

### 1. Topic Name

JSON Serialization

### 2. Definition

Serialization converts Rust data into a format such as JSON. Deserialization converts that format back into Rust data.

### 3. Purpose

APIs and services exchange data as JSON, so backend programs need a reliable way to convert between structs and JSON.

### 4. Syntax

```rust
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
struct Employee {
    id: u32,
    name: String,
    email: Option<String>,
    skills: Vec<String>,
}

let json = serde_json::to_string(&employee)?;
let parsed: Employee = serde_json::from_str(&json)?;
```

### 5. Working Explanation

- `#[derive(Serialize)]` and `#[derive(Deserialize)]` generate conversion code.
- `serde_json::to_string` and `to_string_pretty` produce JSON.
- `serde_json::from_str` reads JSON into a struct.
- Nested structs become nested JSON objects.
- `Option<T>` fields represent optional values.
- `Vec<T>` becomes a JSON array.
- `serde_json::Value` and the `json!` macro work with dynamic JSON.

The examples represent employees and products as JSON.

### 6. Practical Implementation

| Example | Command | Purpose |
| --- | --- | --- |
| `src/10_json/deserialize.rs` | `cargo run --bin deserialize` | Show how to read JSON text into Rust structs with nested, optional, and list fields. |
| `src/10_json/json_basics.rs` | `cargo run --bin json_basics` | Introduce building JSON with the json! macro and reading it through serde_json::Value. |
| `src/10_json/serialize.rs` | `cargo run --bin serialize` | Show how to turn Rust structs with nested, optional, and list fields into JSON. |

### 7. Expected Output

`cargo run --bin serialize`

```text
Employee:
{
  "id": 1,
  "name": "Maya",
  "address": {
    "city": "Seattle",
    "country": "USA"
  },
  "skills": [
    "Rust",
    "SQL"
  ],
  "email": "maya@example.com"
}
Team as a JSON array:
[
  {
...
```

`cargo run --bin deserialize`

```text
Employees:
#1 Maya from Seattle, USA (maya@example.com)
   Skills: Rust, SQL
#2 Leo from Austin, USA (no email)
   Skills: Testing
Products:
#101 Keyboard: 50.00 -> 45.00 (44x3 cm)
   Tags: electronics, office
#102 Notebook: 5.50 -> 5.50 (15x21 cm)
   Tags: stationery
```

### 8. Applications

- REST API request and response bodies
- Configuration files
- Data exchange between services
- Storing structured records

### 9. Practice Exercises

1. Serialize a `Student` struct to JSON.
2. Deserialize a JSON array of products into a vector.
3. Add an optional field and observe how it appears in JSON.

### 10. Learning Outcomes

- Convert structs to JSON and back.
- Handle nested, optional and array data.
- Prepare data models for web APIs.

---

## HTTP and REST API Fundamentals

### 1. Topic Name

HTTP and REST API Fundamentals

### 2. Definition

HTTP is the protocol clients and servers use to exchange requests and responses. A REST API exposes resources through URLs and standard HTTP methods.

### 3. Purpose

Understanding HTTP and REST is the foundation for designing backend services that clients can use in a predictable way.

### 4. Syntax

```http
POST /tasks?notify=true HTTP/1.1
Host: 127.0.0.1:3010
Content-Type: application/json

{"title":"Learn HTTP"}

HTTP/1.1 201 Created
Content-Type: application/json

{"data":{"message":"Request successful"}}
```

### 5. Working Explanation

**Client-server architecture.** A client sends a request and a server processes it and returns a response.

**Request and response.** A request contains a method, a path, headers and an optional body. A response contains a status code, headers and an optional body.

| Method | Purpose |
| --- | --- |
| GET | Read a resource |
| POST | Create a resource |
| PUT | Replace a resource |
| PATCH | Update part of a resource |
| DELETE | Remove a resource |

**Headers** carry metadata such as `Content-Type` and `Authorization`.
**Path parameters** identify a resource, for example `/tasks/1`.
**Query parameters** filter or modify a request, for example `/products?category=electronics`.
**JSON request body** carries structured data for create and update operations.

| Status code | Meaning |
| --- | --- |
| 200 OK | Request succeeded |
| 201 Created | Resource was created |
| 400 Bad Request | Request data is invalid |
| 401 Unauthorized | Authentication is required |
| 404 Not Found | Resource does not exist |
| 500 Internal Server Error | Server could not complete the request |

**REST principles.** Resources are named with nouns, standard HTTP methods describe actions, each request is stateless, and responses use consistent representations and status codes.

### 6. Practical Implementation

| Example | Command |
| --- | --- |
| `src/11_api/http_basics.rs` | `cargo run --bin http_basics` |
| `api.http` | Open with an HTTP client |

```bash
cargo run --bin basic_server
curl http://127.0.0.1:3010/
```

### 7. Expected Output

`cargo run --bin http_basics`

```text
Request from client:
POST /tasks?notify=true HTTP/1.1
Host: 127.0.0.1:3010
Content-Type: application/json

{"title":"Learn HTTP"}

Response from server:
HTTP/1.1 201 Created
Content-Type: application/json
Location: /tasks/1

{"data":{"message":"Request successful"}}

Common HTTP methods:
GET     Read a resource
POST    Create a resource
PUT     Replace a resource
PATCH   Update part of a resource
DELETE  Remove a resource

Common HTTP status codes:
200     OK
201     Created
204     No Content
400     Bad Request
404     Not Found
409     Conflict
422     Unprocessable Entity
500     Internal Server Error
```

### 8. Applications

- Web and mobile application backends
- Communication between services
- Public developer APIs
- Internal administration tools

### 9. Practice Exercises

1. Design REST endpoints for a book library.
2. Choose the correct method and status code for creating, updating and deleting a product.
3. Write a `curl` command that sends a JSON body.

### 10. Learning Outcomes

- Explain the HTTP request-response cycle.
- Use HTTP methods, headers, parameters and status codes.
- Apply REST design principles.

---

## Axum Framework

### 1. Topic Name

Axum Framework

### 2. Definition

Axum is a Rust web framework built on Tokio for creating HTTP servers and APIs.

### 3. Purpose

Axum provides routing, request extraction and response handling so backend developers can build APIs with clear, type-safe handlers.

### 4. Syntax

```rust
use axum::{Json, Router, extract::Path, routing::get};

async fn get_user(Path(id): Path<u32>) -> String {
    format!("User {id}")
}

let app = Router::new().route("/users/{id}", get(get_user));
let listener = tokio::net::TcpListener::bind("127.0.0.1:3010").await.unwrap();
axum::serve(listener, app).await.unwrap();
```

### 5. Working Explanation

- A `Router` maps paths and methods to handler functions.
- Handlers are `async` functions.
- `Path`, `Query` and `Json` extract data from the request.
- `State` gives handlers access to shared application state.
- Handlers return status codes and JSON responses.
- `nest` groups related routes into sub-routers.
- Validation checks incoming data before it is stored.

Every API example uses the same response structure:

```json
{ "data": { "message": "Request successful" } }
```

```json
{ "error": { "message": "Invalid request" } }
```

### 6. Practical Implementation

| Example | Command | Address | Purpose |
| --- | --- | --- | --- |
| `src/11_api/http_basics.rs` | `cargo run --bin http_basics` | `http://127.0.0.1:3010` | Show the parts of an HTTP request and response. |
| `src/11_api/basic_server.rs` | `cargo run --bin basic_server` | `http://127.0.0.1:3010` | Start a basic Axum server with Tokio. |
| `src/11_api/hello_api.rs` | `cargo run --bin hello_api` | `http://127.0.0.1:3030` | Return a JSON greeting. |
| `src/11_api/get_request.rs` | `cargo run --bin get_request` | `http://127.0.0.1:3031` | Return a list of employees. |
| `src/11_api/post_request.rs` | `cargo run --bin post_request` | `http://127.0.0.1:3032` | Create an employee from a JSON body. |
| `src/11_api/put_request.rs` | `cargo run --bin put_request` | `http://127.0.0.1:3033` | Replace an employee record. |
| `src/11_api/patch_request.rs` | `cargo run --bin patch_request` | `http://127.0.0.1:3034` | Update selected employee fields. |
| `src/11_api/delete_request.rs` | `cargo run --bin delete_request` | `http://127.0.0.1:3035` | Delete an employee and return 204. |
| `src/11_api/multiple_routes.rs` | `cargo run --bin multiple_routes` | `http://127.0.0.1:3011` | Combine GET, POST, PUT, PATCH and DELETE routes. |
| `src/11_api/path_parameters.rs` | `cargo run --bin path_parameters` | `http://127.0.0.1:3012` | Read identifiers from the URL path. |
| `src/11_api/query_parameters.rs` | `cargo run --bin query_parameters` | `http://127.0.0.1:3013` | Filter results with typed query structs. |
| `src/11_api/request_headers.rs` | `cargo run --bin request_headers` | `http://127.0.0.1:3036` | Read request headers and add a response header. |
| `src/11_api/json_request.rs` | `cargo run --bin json_request` | `http://127.0.0.1:3014` | Deserialize and validate a JSON request. |
| `src/11_api/json_response.rs` | `cargo run --bin json_response` | `http://127.0.0.1:3037` | Serialize structs, lists and nested data. |
| `src/11_api/status_codes.rs` | `cargo run --bin status_codes` | `http://127.0.0.1:3015` | Return meaningful HTTP status codes. |
| `src/11_api/request_validation.rs` | `cargo run --bin request_validation` | `http://127.0.0.1:3038` | Validate employee and task input. |
| `src/11_api/shared_state.rs` | `cargo run --bin shared_state` | `http://127.0.0.1:3039` | Share in-memory storage across handlers. |
| `src/11_api/async_handlers.rs` | `cargo run --bin async_handlers` | `http://127.0.0.1:3040` | Run asynchronous work inside handlers. |
| `src/11_api/middleware.rs` | `cargo run --bin middleware` | `http://127.0.0.1:3041` | Log requests, responses and timing. |
| `src/11_api/cors.rs` | `cargo run --bin cors` | `http://127.0.0.1:3042` | Allow requests from a local frontend origin. |
| `src/11_api/router_nesting.rs` | `cargo run --bin router_nesting` | `http://127.0.0.1:3043` | Group routes under `/api/v1`. |
| `src/11_api/response_models.rs` | `cargo run --bin response_models` | `http://127.0.0.1:3016` | Reuse success and error response models. |
| `src/11_api/pagination.rs` | `cargo run --bin pagination` | `http://127.0.0.1:3045` | Return one page of employees. |
| `src/11_api/search_filter.rs` | `cargo run --bin search_filter` | `http://127.0.0.1:3046` | Search and filter employees and tasks. |
| `src/11_api/health_check.rs` | `cargo run --bin health_check` | `http://127.0.0.1:3047` | Report service health. |
| `src/11_api/employee_api.rs` | `cargo run --bin employee_api` | `http://127.0.0.1:3048` | Employee management REST API. |
| `src/11_api/task_api.rs` | `cargo run --bin task_api` | `http://127.0.0.1:3049` | Task management REST API. |

Test with `curl` while the matching server is running:

```bash
curl http://127.0.0.1:3010/health
curl -X POST http://127.0.0.1:3011/notes -H "Content-Type: application/json" -d '{"title":"Ownership","content":"Revise borrowing rules"}'
curl http://127.0.0.1:3012/users/1
curl "http://127.0.0.1:3013/products?category=electronics&max_price=1000"
curl -X POST http://127.0.0.1:3014/employees -H "Content-Type: application/json" -d '{"name":"Asha Rao","email":"asha@example.com","department":"Engineering"}'
curl http://127.0.0.1:3015/items/50
curl http://127.0.0.1:3016/courses/0
```

The same requests are available in `api.http`.

### 7. Expected Output

```text
GET  :3010/health          200 {"data":{"message":"Server is healthy"}}
POST :3011/notes           201 {"data":{"id":2,"title":"Ownership","content":"Revise borrowing rules"}}
GET  :3012/users/1         200 {"data":{"id":1,"name":"Asha"}}
GET  :3013/products?...    200 {"data":[{"name":"Mouse","category":"electronics","price":800}]}
POST :3014/employees       201 {"data":{"id":1,"name":"Asha Rao","email":"asha@example.com","department":"Engineering"}}
GET  :3015/items/50        404 {"error":{"message":"Item not found"}}
GET  :3016/courses/0       400 {"error":{"message":"Invalid request"}}
```

### 8. Applications

- REST APIs
- Microservices
- Internal tools
- Health-check and monitoring endpoints

### 9. Practice Exercises

1. Add a new GET route that returns a list of courses.
2. Create a POST handler that validates a product price.
3. Add a query parameter that sorts a list of results.

### 10. Learning Outcomes

- Build and run an Axum server.
- Handle path, query and JSON inputs.
- Return consistent responses and status codes.

---

## REST API Development

### 1. Topic Name

REST API Development with Rust and Axum

### 2. Definition

A REST API is an interface that lets clients work with resources such as employees and tasks through URLs and HTTP methods. Each request describes one operation, and the server answers with a status code and a representation of the resource, usually JSON.

### 3. Purpose

This section brings the individual API concepts together so that a complete, predictable backend service can be built and tested.

### 4. Syntax

```rust
let app = Router::new()
    .route("/employees", get(list_employees).post(create_employee))
    .route(
        "/employees/{id}",
        get(get_employee)
            .put(replace_employee)
            .patch(update_employee)
            .delete(delete_employee),
    )
    .with_state(state);
```

### 5. Working Explanation

#### Introduction to REST API

Resources are named with plural nouns such as `/employees` and `/tasks`. The HTTP method states the action, and the URL identifies the resource. Each request carries all the information the server needs to process it.

#### HTTP fundamentals

HTTP follows a client-server model. The client sends a request made of a method, a path, headers and an optional body. The server replies with a status code, headers and an optional body. `Content-Type: application/json` tells the receiver that the body is JSON.

#### Axum framework

Axum runs on the Tokio runtime. `TcpListener` accepts connections, `Router` selects a handler, and `axum::serve` runs the server.

#### Routes and handlers

A route connects a method and path to an `async` handler function. `nest` places a group of routes under a prefix, and `merge` combines separate route groups. `router_nesting` exposes `/api/v1/employees`, `/api/v1/tasks` and `/api/v1/products`.

#### Request and response

Handlers read input through extractors and return a value that implements `IntoResponse`. `HeaderMap` gives access to request headers, and response headers can be added with `response.headers_mut()`.

Successful responses use a `data` field and failures use an `error` field:

```json
{ "data": { "id": 1, "name": "Rahul" } }
```

```json
{ "error": { "message": "Employee not found" } }
```

`204 No Content` responses have an empty body. The root route of `basic_server` returns plain text.

#### JSON handling

`#[derive(Deserialize)]` converts a request body into a struct, and `#[derive(Serialize)]` converts a struct into a response. Optional fields use `Option<T>`. Separate input and output structs keep the client from choosing server-managed values such as `id`.

#### Path and query parameters

`Path<u32>` reads an identifier from `/employees/{id}`. `Query<T>` fills a struct from the query string, such as `/employees?department=IT`. Query parameters are also used for search (`?search=Rahul`) and pagination (`?page=1&limit=10`).

#### HTTP status codes

| Status code | When it is used |
| --- | --- |
| 200 OK | A read or update succeeded |
| 201 Created | A new resource was created |
| 204 No Content | A resource was deleted |
| 400 Bad Request | The request is malformed or a required field is missing |
| 404 Not Found | The resource does not exist |
| 409 Conflict | The resource already exists |
| 422 Unprocessable Entity | A field value breaks a validation rule |
| 500 Internal Server Error | The server could not complete the request |

#### Shared state

Application data is stored in a struct wrapped in `Arc` and passed with `with_state`. Handlers receive it through `State`. A `Mutex` protects each collection, and an `AtomicU32` produces unique identifiers.

```rust
struct AppState {
    employees: Mutex<Vec<Employee>>,
    next_id: AtomicU32,
}
```

#### Middleware

Middleware runs before and after a handler. `middleware::from_fn` turns an async function into a layer, and `.layer()` applies it to a router. The logging middleware records only the method, path, status and elapsed time.

```rust
async fn log_requests(request: Request, next: Next) -> Response {
    println!("Request: {} {}", request.method(), request.uri().path());
    let response = next.run(request).await;
    println!("Response: {}", response.status());
    response
}

let app = Router::new()
    .route("/", get(home))
    .layer(middleware::from_fn(log_requests));
```

#### CORS

Browsers restrict calls from a frontend to an API on a different origin. `CorsLayer` from `tower-http` allows the local frontend at `http://localhost:5173`, the methods GET, POST, PUT, PATCH and DELETE, and the `Content-Type` and `Accept` headers. A frontend running on that origin can call the API with:

```javascript
const response = await fetch("http://127.0.0.1:3042/employees");
const { data } = await response.json();
```

#### API validation

Invalid input is rejected before it reaches storage. The validation rules cover empty names, email format, identifiers, missing required fields, task status values, negative salaries and empty task titles. `JsonRejection`, `PathRejection` and `QueryRejection` let handlers return the standard error format.

#### Employee management API

`employee_api` stores employees in memory and supports create, list, read, replace, partial update and delete. The list endpoint accepts `search`, `department`, `page` and `limit`.

```text
GET     /health
GET     /employees
GET     /employees/{id}
POST    /employees
PUT     /employees/{id}
PATCH   /employees/{id}
DELETE  /employees/{id}
```

#### Task management API

`task_api` manages tasks with an `id`, `title`, `description` and `status`. Allowed statuses are `pending`, `in_progress` and `completed`. The list endpoint accepts `status` and `search`.

```text
GET     /health
GET     /tasks
GET     /tasks/{id}
POST    /tasks
PUT     /tasks/{id}
PATCH   /tasks/{id}
PATCH   /tasks/{id}/status
DELETE  /tasks/{id}
```

#### API testing

Start one server with `cargo run --bin <name>` and send requests with `curl` or from `api.http`. Automated tests call the router directly with `oneshot` from `tower` and run with `cargo test`.

### 6. Practical Implementation

```bash
cargo run --bin employee_api
```

```bash
curl http://127.0.0.1:3048/health
curl "http://127.0.0.1:3048/employees?department=IT&page=1&limit=10"
curl "http://127.0.0.1:3048/employees?search=Rahul"
curl http://127.0.0.1:3048/employees/1
curl -X POST http://127.0.0.1:3048/employees -H "Content-Type: application/json" -d '{"name":"Meera","department":"Finance"}'
curl -X PUT http://127.0.0.1:3048/employees/4 -H "Content-Type: application/json" -d '{"name":"Meera Iyer","department":"Finance"}'
curl -X PATCH http://127.0.0.1:3048/employees/4 -H "Content-Type: application/json" -d '{"department":"IT"}'
curl -i -X DELETE http://127.0.0.1:3048/employees/4
```

```bash
cargo run --bin task_api
```

```bash
curl http://127.0.0.1:3049/health
curl "http://127.0.0.1:3049/tasks?status=pending"
curl "http://127.0.0.1:3049/tasks?search=rust"
curl -X POST http://127.0.0.1:3049/tasks -H "Content-Type: application/json" -d '{"title":"Learn Axum","description":"Practice routing","status":"pending"}'
curl -X PATCH http://127.0.0.1:3049/tasks/2/status -H "Content-Type: application/json" -d '{"status":"completed"}'
curl -i -X DELETE http://127.0.0.1:3049/tasks/2
```

Other examples:

```bash
curl http://127.0.0.1:3036/headers -H "X-Client-Name: practice-client"
curl -i http://127.0.0.1:3041/api/employees
curl -i http://127.0.0.1:3042/employees -H "Origin: http://localhost:5173"
curl http://127.0.0.1:3043/api/v1/employees
curl "http://127.0.0.1:3045/employees?page=1&limit=10"
curl http://127.0.0.1:3047/health
```

### 7. Expected Output

```text
GET    /health                  200 {"data":{"status":"healthy"}}
GET    /employees?page=1&limit=2 200 {"data":[{"id":1,"name":"Rahul","department":"IT"},{"id":2,"name":"Priya","department":"HR"}],"pagination":{"page":1,"limit":2,"total":3}}
POST   /employees               201 {"data":{"id":4,"name":"Meera","department":"Finance"}}
DELETE /employees/4             204
GET    /employees/99            404 {"error":{"message":"Employee not found"}}
GET    /tasks/1                 200 {"data":{"id":1,"title":"Learn Rust","description":"Practice REST API development","status":"pending"}}
POST   /tasks (empty title)     422 {"error":{"message":"Task title cannot be empty"}}
```

### 8. Applications

- Employee and HR systems
- Task and project trackers
- Backends for web and mobile frontends
- Internal service APIs

### 9. Practice Exercises

1. Add a `location` field to the employee API and filter by it.
2. Add pagination to the task API.
3. Apply the logging middleware to the employee API.
4. Move the employee and task routes under `/api/v1`.

### 10. Learning Outcomes

- Design resource-oriented REST endpoints.
- Build CRUD operations with Axum handlers.
- Read path, query, header and JSON input.
- Validate requests and return suitable status codes.
- Share state safely between concurrent handlers.
- Add middleware and configure CORS for a known origin.
- Organize routes and test APIs with `curl`, `api.http` and `cargo test`.

---

## PostgreSQL Integration

### 1. Topic Name

PostgreSQL Integration

### 2. Definition

PostgreSQL is an open-source relational database. SQLx is an asynchronous Rust library for connecting to databases and running SQL queries.

### 3. Purpose

A database stores application data permanently and allows it to be queried, updated and shared reliably.

### 4. Syntax

```rust
let pool = PgPoolOptions::new().max_connections(5).connect(&database_url).await?;

let employee = sqlx::query_as::<_, Employee>("SELECT id, name FROM employees WHERE id = $1")
    .bind(1)
    .fetch_optional(&pool)
    .await?;
```

### 5. Working Explanation

1. Create a database with `createdb rust_practice`.
2. Copy `.env.example` to `.env` and set `DATABASE_URL`.
3. `connection.rs` reads `DATABASE_URL` and creates a connection pool.
4. `schema.sql` creates the `employees` and `tasks` tables.
5. `crud_operations.rs` runs insert, select, update and delete queries.

A connection pool reuses open connections. Parameterized queries pass values with `$1`, `$2` and `bind`, which keeps data separate from SQL. `#[derive(FromRow)]` maps database rows to Rust structs.

### 6. Practical Implementation

| File | Role |
| --- | --- |
| `src/12_database/schema.sql` | Table definitions |
| `src/12_database/connection.rs` | Environment loading and connection pool |
| `src/12_database/crud_operations.rs` | Employee CRUD operations |
| `.env.example` | Template for `DATABASE_URL` |
| `src/13_projects/task_api/storage.rs` | Task storage in PostgreSQL |

```bash
cargo run --bin database_connection
cargo run --bin crud_operations
```

### 7. Expected Output

```text
Connected to PostgreSQL. Test query returned 1.
Practice tables are ready.

Inserted:
#1 Ananya Rao <sample.employee@example.com> | Engineering | 60000.00
All employees:
#1 Ananya Rao <sample.employee@example.com> | Engineering | 60000.00
Updated:
#1 Ananya Rao <sample.employee@example.com> | Engineering | 65000.00
Selected by id:
#1 Ananya Rao <sample.employee@example.com> | Engineering | 65000.00
Deleted sample employee: true
```

The generated `id` depends on the current contents of the table.

### 8. Applications

- Persistent storage for web applications
- User and employee records
- Task and order management
- Reporting queries

### 9. Practice Exercises

1. Add a query that lists employees in one department.
2. Update an employee's department by id.
3. Count the number of employees in the table.

### 10. Learning Outcomes

- Connect Rust to PostgreSQL with SQLx.
- Keep credentials in environment variables.
- Implement CRUD operations with parameterized queries.

---

## Learning Outcomes

### 1. Topic Name

Learning Outcomes

### 2. Definition

Learning outcomes describe the knowledge and skills demonstrated by the programs in this repository.

### 3. Purpose

This summary connects the individual topics and shows how they build toward backend development.

### 4. Syntax

```bash
cargo run --bin hello_world
cargo run --bin basic_server
cargo run --bin task_management_api
cargo test
```

### 5. Working Explanation

The repository moves from basic syntax to data modeling, error handling, concurrency, JSON and finally web APIs backed by PostgreSQL. Each stage reuses the ideas from the stages before it. The task management API combines structs, enums, `Result`, async functions, Serde, Axum and SQLx in one application.

### 6. Practical Implementation

- Topic examples in `src/`
- Mini projects in `src/13_projects/`
- Database integration in `src/12_database/`
- Practice exercises in `docs/exercises.md`

### 7. Expected Output

Running `cargo run --bin task_management_api` and sending `GET /health` returns:

```json
{"data":{"message":"Task API is running"}}
```

### 8. Applications

- Building command-line utilities
- Designing data models
- Developing REST APIs
- Connecting services to relational databases

### 9. Practice Exercises

1. Extend the task API with a priority field.
2. Add a search endpoint to the notes API.
3. Store the employee management records in PostgreSQL.

### 10. Learning Outcomes

- Write clear Rust programs using fundamentals, control flow and functions.
- Apply ownership, borrowing and lifetimes.
- Use collections, structs, enums, traits and generics.
- Handle errors and work with files.
- Use threads and asynchronous tasks.
- Serialize and deserialize JSON.
- Build REST APIs with Axum and integrate PostgreSQL with SQLx.
- Apply validation, shared state, middleware, CORS, pagination and filtering in APIs.
