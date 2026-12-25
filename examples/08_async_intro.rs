use std::future::{Future, pending};
use std::pin::pin;
use std::task::{Context, Poll, Waker};

async fn greet() -> String {
    String::from("hello from async rust")
}

// One poll for observation only. A real executor keeps pending futures and
// supplies a waker that schedules them again when they can make progress.
// 这里只观察一次轮询。真正的执行器会保留未就绪的任务，并在收到唤醒时重新调度。
fn poll_once<F: Future>(future: F) -> Poll<F::Output> {
    let mut context = Context::from_waker(Waker::noop());
    pin!(future).poll(&mut context)
}

fn main() {
    println!("greet()    {:?}", poll_once(greet()));
    println!("pending()  {:?}", poll_once(pending::<()>()));
    println!("A future can be ready or pending. · Future 可能已经就绪，也可能仍需等待。");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn distinguishes_ready_and_pending_without_spinning() {
        assert_eq!(
            poll_once(greet()),
            Poll::Ready("hello from async rust".into())
        );
        assert_eq!(poll_once(pending::<()>()), Poll::Pending);
    }
}
