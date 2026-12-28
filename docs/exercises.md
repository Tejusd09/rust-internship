# Practice Exercises

## Rust Fundamentals Exercises

Write a separate Rust program for each exercise.

1. Print your name, course and city on separate lines.
2. Declare a mutable counter, increase it three times and print the result.
3. Shadow a string `"25"` with its integer value and add 5.
4. Define a constant for the number of items in a box and calculate the total items in 7 boxes.
5. Declare one value of each type: `i32`, `u8`, `f64`, `bool` and `char`.
6. Convert an `f64` price to an `i32` and print both values.
7. Read a user's name and favorite language and print a greeting.
8. Print a formatted bill with item name, quantity and price columns.
9. Calculate the perimeter and area of a square.
10. Convert a given amount from EUR to INR using a rate entered by the user.

---

## Operators Exercises

Write a separate Rust program for each exercise.

1. Print the sum, difference, product, quotient and remainder of two numbers.
2. Start with a wallet balance and update it using compound assignment operators.
3. Compare two students' marks and print the result of each comparison operator.
4. Check whether a person can apply for a loan based on age and income.
5. Use bitwise OR to combine two flags and bitwise AND to test one flag.
6. Evaluate `10 + 4 * 3 - 2` and explain the order of operations.
7. Determine whether a number is divisible by both 3 and 5.

---

## Control Flow Exercises

Write a separate Rust program for each exercise.

1. Print whether a number is positive, negative or zero.
2. Find the smallest of three numbers.
3. Use `match` to map a menu number to a menu action.
4. Print the multiplication table of 9.
5. Calculate the sum of numbers from 1 to 100 with a `for` loop.
6. Count the digits in a number with a `while` loop.
7. Use `loop` to find the first number above 50 divisible by 7.
8. Print numbers from 1 to 20, skipping multiples of 4.
9. Check whether a number is an Armstrong number.
10. Print the Fibonacci series up to a given limit.

---

## Functions Exercises

Write a separate Rust program for each exercise.

1. Write a function that prints a welcome banner.
2. Write a function that accepts length and width and returns the area.
3. Write a function that returns the quotient and remainder as a tuple.
4. Use an `if` expression to assign a shipping fee.
5. Create a closure that adds a fixed bonus to a salary.
6. Write a higher-order function that applies an operation to every item in a slice.
7. Build a calculator with one function per operation.
8. Write a function that calculates the percentage of marks obtained.

---

## Ownership and Borrowing Exercises

Write a separate Rust program for each exercise.

1. Create a `String`, move it into a function and return it back to the caller.
2. Clone a vector and modify the clone while keeping the original unchanged.
3. Write a function that borrows a vector and returns its sum.
4. Write a function that takes `&mut String` and converts it to uppercase.
5. Return the last word of a sentence as a string slice.
6. Pass a slice of an array to a function that finds the maximum value.
7. Write a function with a lifetime annotation that returns the shorter of two strings.
8. Create a struct that holds a string slice and print its contents.

---

## Collections Exercises

Write a separate Rust program for each exercise.

1. Store the marks of five subjects in an array and print the highest mark.
2. Return a student's name and grade from a function using a tuple.
3. Add, remove and sort items in a vector of product names.
4. Reverse the words in a sentence.
5. Use a `HashMap` to store product prices and look up a price by name.
6. Filter numbers greater than 10 and collect their squares.
7. Use `fold` to calculate the total value of an inventory.
8. Remove duplicate words from a list while keeping their original order.
9. Count the frequency of each word in a paragraph.

---

## Structs, Enums, Traits and Generics Exercises

Write a separate Rust program for each exercise.

1. Create a `Book` struct and initialize two books.
2. Create a tuple struct for a distance in meters.
3. Add methods to a `Rectangle` struct for area and perimeter.
4. Define a `TaskStatus` enum and print a message for each variant.
5. Define a `Shape` trait and implement it for a circle and a square.
6. Write a generic function that returns the first element of a slice.
7. Create a generic `Pair<T, U>` struct with a method to swap its values.
8. Use a trait bound so a generic function accepts only types implementing `Display`.

---

## Concurrency and Async Exercises

Write a separate Rust program for each exercise.

1. Spawn two threads that print different messages and join both.
2. Return a computed value from a spawned thread.
3. Send five numbers from a worker thread to the main thread through a channel.
4. Use `Arc<Mutex<i32>>` to increment a shared counter from four threads.
5. Write an async function that returns a greeting and await it on a Tokio runtime.
6. Run three async functions concurrently with `tokio::join!`.
7. Start several tasks with `tokio::spawn` and collect their results.

---

## Backend Development Exercises

Write a separate Rust program for each exercise.

1. Create an Axum server with a `/welcome` route.
2. Add a route `/books/{id}` that reads a path parameter.
3. Add a search route that accepts a `keyword` query parameter.
4. Create a POST route that accepts a JSON product and validates its name and price.
5. Store products in shared state and implement list, create, update and delete routes.
6. Return the standard `data` and `error` response structures from every handler.
7. Test each route with `curl` and add the requests to an `.http` file.
8. Add a PostgreSQL query that lists tasks with a given status.
9. Extend the task management API with a priority field.

---

## REST API Development Exercises

Write a separate Axum program for each exercise. Use the `data` and `error` response structures.

### HTTP and routing

1. Describe the method, path, headers and body of a request that creates a book.
2. Create an Axum server with `GET /` and `GET /health`.
3. Add GET, POST, PUT, PATCH and DELETE routes for a `/books` resource.
4. Group book and author routes under `/api/v1` using `nest` and `merge`.

### Parameters and JSON

5. Read a book identifier from `/books/{id}` with `Path`.
6. Filter books with a typed `Query` struct for `author` and `max_price`.
7. Read an `X-Request-Id` header and return it in the response headers.
8. Deserialize a JSON request with an optional `subtitle` field and return a separate response struct.

### Status codes, state and validation

9. Return 201 for creation, 204 for deletion, 404 for a missing book and 409 for a duplicate title.
10. Store books in `Arc<Mutex<Vec<Book>>>` and generate identifiers with `AtomicU32`.
11. Reject empty titles, invalid identifiers, missing fields and negative prices with JSON error responses.
12. Write an async handler that loads two values concurrently with `tokio::join!`.

### Middleware and CORS

13. Add middleware with `middleware::from_fn` that logs the method, path and status of each request.
14. Measure how long each request takes and return the value in a response header.
15. Configure `CorsLayer` to allow only `http://localhost:5173`.

### Employee and task APIs

16. Add an optional `location` field to `employee_api` and support filtering by it.
17. Sort the employee list by name when `sort=name` is provided.
18. Add `page` and `limit` pagination to `task_api`.
19. Add a `priority` field to tasks and validate its allowed values.
20. Return 409 when a task with the same title already exists.

### API testing

21. Test every employee and task endpoint with `curl`.
22. Add the new requests to `api.http`.
23. Write a `cargo test` case that checks the status code of a missing employee.
