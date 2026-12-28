use tokio::task::yield_now;

async fn prepare_dish(dish: &str, steps: u32) -> String {
    for step in 1..=steps {
        println!("{dish}: step {step} of {steps}");

        yield_now().await;
    }
    format!("{dish} is ready")
}

async fn count_orders(table_number: u32) -> u32 {
    yield_now().await;
    table_number * 2
}

async fn run_with_join() {
    println!("Running with tokio::join!:");

    let (soup, salad) = tokio::join!(prepare_dish("Soup", 2), prepare_dish("Salad", 2));
    println!("{soup}");
    println!("{salad}");
}

async fn run_with_spawn() {
    println!("Running with tokio::spawn:");

    let mut handles = Vec::new();
    for table_number in 1..=3 {
        handles.push((table_number, tokio::spawn(count_orders(table_number))));
    }

    let mut total_orders = 0;
    for (table_number, handle) in handles {
        let orders = handle.await.expect("A task failed");
        println!("Table {table_number} has {orders} orders");
        total_orders += orders;
    }
    println!("Total orders: {total_orders}");
}

#[tokio::main]
async fn main() {
    run_with_join().await;
    run_with_spawn().await;
}
