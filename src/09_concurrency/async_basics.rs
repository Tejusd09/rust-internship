use tokio::runtime::Runtime;
use tokio::task::yield_now;

fn fetch_user_sync(user_id: u32) -> String {
    println!("Sync: fetching user {user_id}");
    format!("User {user_id}")
}

async fn fetch_user_async(user_id: u32) -> String {
    println!("Async: fetching user {user_id}");

    yield_now().await;
    format!("User {user_id}")
}

async fn fetch_score_async(user_id: u32) -> u32 {
    println!("Async: fetching score for user {user_id}");
    yield_now().await;
    user_id * 10
}

async fn show_profile(user_id: u32) {
    let user = fetch_user_async(user_id).await;
    let score = fetch_score_async(user_id).await;
    println!("{user} has a score of {score}");
}

fn main() {
    let sync_user = fetch_user_sync(1);
    println!("Sync result: {sync_user}");

    let runtime = Runtime::new().expect("Could not create the Tokio runtime");

    let pending_user = fetch_user_async(2);
    println!("The future is created, but its body has not run yet.");

    let async_user = runtime.block_on(pending_user);
    println!("Async result: {async_user}");

    runtime.block_on(show_profile(3));
}
