use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

async fn greet() -> String {
    String::from("hello from async rust")
}

fn block_on<F: Future>(future: F) -> F::Output {
    let waker = dummy_waker();
    let mut context = Context::from_waker(&waker);
    let mut future = Box::pin(future);

    loop {
        match Future::poll(Pin::as_mut(&mut future), &mut context) {
            Poll::Ready(value) => return value,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

fn dummy_waker() -> Waker {
    unsafe fn clone(_: *const ()) -> RawWaker {
        RawWaker::new(std::ptr::null(), &VTABLE)
    }

    unsafe fn wake(_: *const ()) {}
    unsafe fn wake_by_ref(_: *const ()) {}
    unsafe fn drop(_: *const ()) {}

    static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, wake, wake_by_ref, drop);

    let raw = RawWaker::new(std::ptr::null(), &VTABLE);

    // SAFETY: 这里构造的是一个最小可用的空 waker，只用于立即就绪的 future 示例。
    unsafe { Waker::from_raw(raw) }
}

fn main() {
    let result = block_on(greet());
    println!("{result}");
    println!("这个示例展示了 async fn 会返回 Future，需要 executor 驱动。");
}
