use std::sync::mpsc;
use std::thread;

struct Message {
    producer_id: u32,
    text: String,
}

fn build_message(producer_id: u32, step: u32) -> Message {
    Message {
        producer_id,
        text: format!("finished step {step}"),
    }
}

fn main() {
    let (sender, receiver) = mpsc::channel::<Message>();

    let mut handles = Vec::new();
    for producer_id in 1..=3 {
        let producer_sender = sender.clone();
        let handle = thread::spawn(move || {
            for step in 1..=2 {
                let message = build_message(producer_id, step);
                producer_sender
                    .send(message)
                    .expect("The receiver was dropped");
            }
        });
        handles.push(handle);
    }

    drop(sender);

    let mut received_count = 0;
    for message in receiver {
        println!("Producer {} {}", message.producer_id, message.text);
        received_count += 1;
    }

    for handle in handles {
        handle.join().expect("A producer thread panicked");
    }

    println!("Received {received_count} messages in total.");
}
