use course_ab_service::{local_bucket, stable_assignment, ServiceError};
use std::env;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll, RawWaker, RawWakerVTable, Waker};

unsafe fn noop(_: *const ()) -> RawWaker { RawWaker::new(std::ptr::null(), &VTABLE) }
unsafe fn clone(_: *const ()) -> RawWaker { noop(std::ptr::null()) }
unsafe fn wake(_: *const ()) {}
static VTABLE: RawWakerVTable = RawWakerVTable::new(clone, wake, wake, wake);

fn block_on<F: Future>(mut future: F) -> F::Output {
    let waker = unsafe { Waker::from_raw(noop(std::ptr::null())) };
    let mut context = Context::from_waker(&waker);
    let mut future = unsafe { Pin::new_unchecked(&mut future) };
    loop { if let Poll::Ready(value) = future.as_mut().poll(&mut context) { return value; } }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() == 1 {
        println!("local bucket preview: learner-17 -> {}", local_bucket("learner-17"));
        println!("set INFRAI_API_KEY, then pass: <course_id> <learner_id> <existing_flag_key> <deadline_epoch>");
        return;
    }
    if args.len() != 5 { eprintln!("usage: course-ab-service <course_id> <learner_id> <existing_flag_key> <deadline_epoch>"); return; }
    let deadline = match args[4].parse::<i64>() { Ok(value) => value, Err(_) => { eprintln!("deadline_epoch must be an integer"); return; } };
    match block_on(stable_assignment(&args[1], &args[2], &args[3], deadline)) {
        Ok(result) => println!("{}", result.educator_report),
        Err(ServiceError::Infrai { code, message, status }) => eprintln!("Infrai rejected request: {} ({}, HTTP {})", message, code, status),
        Err(error) => eprintln!("service error: {:?}", error),
    }
}
