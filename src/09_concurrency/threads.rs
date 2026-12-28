use std::thread;

fn sum_up_to(limit: u64) -> u64 {
    (1..=limit).sum()
}

fn main() {
    let greeting_handle = thread::spawn(|| {
        println!("Hello from a worker thread!");
    });

    greeting_handle
        .join()
        .expect("The greeting thread panicked");

    let mut handles = Vec::new();
    for limit in [10, 100, 1000] {
        let handle = thread::spawn(move || {
            let total = sum_up_to(limit);
            (limit, total)
        });
        handles.push(handle);
    }

    for handle in handles {
        let (limit, total) = handle.join().expect("A worker thread panicked");
        println!("Sum from 1 to {limit} is {total}");
    }

    println!("All threads have finished.");
}
