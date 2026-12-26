use std::sync::{Arc, Mutex, mpsc};
use std::thread;

fn worker_messages(build_message: fn(usize) -> String) -> Vec<String> {
    thread::scope(|scope| {
        let (sender, receiver) = mpsc::channel();

        for id in 0..3 {
            let thread_sender = sender.clone();
            scope.spawn(move || {
                let message = build_message(id);
                thread_sender.send(message).unwrap();
            });
        }

        // The receiver stops when all senders are gone. The scope also
        // waits for each thread and propagates any worker panic.
        drop(sender);
        receiver.into_iter().collect()
    })
}

fn main() -> Result<(), String> {
    let messages = worker_messages(|id| format!("worker {id} finished"));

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

    let total = *counter.lock().unwrap();
    rust_learning_project::write_example(|out| {
        for message in messages {
            writeln!(out, "{message}")?;
        }
        writeln!(out, "counter = {total}")
    })
}

#[cfg(test)]
mod tests {
    use super::worker_messages;

    #[test]
    fn each_worker_sends_once_in_any_order() {
        let mut messages = worker_messages(|id| id.to_string());
        messages.sort();
        assert_eq!(messages, ["0", "1", "2"]);
    }

    #[test]
    fn a_worker_panic_cannot_look_like_successful_channel_closure() {
        let result = std::panic::catch_unwind(|| {
            worker_messages(|id| {
                assert_ne!(id, 1, "simulated worker failure");
                id.to_string()
            })
        });
        assert!(result.is_err(), "a partial batch looked complete");
    }
}
