use std::sync::{Arc, Mutex, mpsc};
use std::thread;

fn main() {
    let (sender, receiver) = mpsc::channel();

    for id in 0..3 {
        let thread_sender = sender.clone();
        thread::spawn(move || {
            let message = format!("worker {id} finished");
            thread_sender.send(message).unwrap();
        });
    }

    drop(sender);

    for message in receiver {
        println!("{message}");
    }

    let counter = Arc::new(Mutex::new(0));
    let mut handles = Vec::new();

    for _ in 0..10 {
        let shared_counter = Arc::clone(&counter);
        let handle = thread::spawn(move || {
            let mut value = shared_counter.lock().unwrap();
            *value += 1;
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().unwrap();
    }

    println!("counter = {}", *counter.lock().unwrap());
}
