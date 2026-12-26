use std::future::{Future, pending, poll_fn, ready};
use std::pin::pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::task::{Context, Poll, Wake, Waker};

async fn greet() -> String {
    // This await completes in the current poll.
    let message = ready("hello from async rust").await;
    String::from(message)
}

// One poll for observation only. A real executor keeps pending futures and
// supplies a waker that schedules them again when they can make progress.
// 这里只观察一次轮询。真正的执行器会保留未就绪的任务，并在收到唤醒时重新调度。
fn poll_once<F: Future>(future: F) -> Poll<F::Output> {
    let mut context = Context::from_waker(Waker::noop());
    pin!(future).poll(&mut context)
}

async fn greet_after_yield() -> String {
    let mut yielded = false;
    poll_fn(|cx| {
        if yielded {
            return Poll::Ready(());
        }
        yielded = true;
        cx.waker().wake_by_ref();
        Poll::Pending
    })
    .await;
    greet().await
}

#[derive(Default)]
struct WakeFlag(AtomicBool);

impl Wake for WakeFlag {
    fn wake(self: Arc<Self>) {
        self.0.store(true, Ordering::SeqCst);
    }
}

struct Observation<T> {
    first: Poll<T>,
    woken: bool,
    second: Option<Poll<T>>,
}

// Observe one synchronous notification. We never wait for a later wake or spin.
// 只观察第一次轮询期间发出的唤醒请求，最多再轮询一次。
fn observe<F: Future>(future: F) -> Observation<F::Output> {
    let flag = Arc::new(WakeFlag::default());
    let waker = Waker::from(Arc::clone(&flag));
    let mut cx = Context::from_waker(&waker);
    let mut future = pin!(future);
    let first = future.as_mut().poll(&mut cx);
    let woken = flag.0.load(Ordering::SeqCst);
    let second = if first.is_pending() && woken {
        Some(future.as_mut().poll(&mut cx))
    } else {
        None
    };
    Observation {
        first,
        woken,
        second,
    }
}

fn main() -> Result<(), String> {
    let args = rust_learning_project::cli_args()?;
    match args.as_slice() {
        [] => rust_learning_project::write_example(|out| {
            writeln!(out, "greet()    {:?}", poll_once(greet()))?;
            writeln!(out, "pending()  {:?}", poll_once(pending::<()>()))?;
            writeln!(
                out,
                "A future can be ready or pending. · Future 可能已经就绪，也可能仍需等待。"
            )
        }),
        [mode] if mode == "--wake" => rust_learning_project::write_example(|out| {
            for (name, result) in [
                ("greet", observe(greet())),
                ("greet_after_yield", observe(greet_after_yield())),
                ("pending", observe(pending::<String>())),
            ] {
                writeln!(
                    out,
                    "{name}  first={:?}  wake={}  second={:?}",
                    result.first, result.woken, result.second
                )?;
            }
            Ok(())
        }),
        _ => Err("Usage: cargo run --example 08_async_intro -- [--wake]".into()),
    }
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

    #[test]
    fn an_await_can_finish_immediately() {
        let result = observe(greet());
        assert_eq!(result.first, Poll::Ready("hello from async rust".into()));
        assert!(!result.woken);
        assert_eq!(result.second, None);
    }

    #[test]
    fn a_wake_allows_the_same_future_to_resume() {
        let result = observe(greet_after_yield());
        assert_eq!(result.first, Poll::Pending);
        assert!(result.woken);
        assert_eq!(
            result.second,
            Some(Poll::Ready("hello from async rust".into()))
        );
    }

    #[test]
    fn no_second_poll_without_a_wake_or_after_completion() {
        assert_eq!(observe(pending::<()>()).second, None);
        let done = observe(poll_fn(|cx| {
            cx.waker().wake_by_ref();
            Poll::Ready(())
        }));
        assert!(done.woken);
        assert_eq!(done.second, None);
    }

    #[test]
    fn a_wake_does_not_guarantee_completion() {
        let mut calls = 0;
        let result = observe(poll_fn(|cx| {
            calls += 1;
            assert!(calls <= 2);
            cx.waker().wake_by_ref();
            Poll::<()>::Pending
        }));
        assert_eq!(calls, 2);
        assert_eq!(result.second, Some(Poll::Pending));
    }
}
