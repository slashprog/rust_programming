use std::thread;
use std::sync::{Arc, Mutex};

fn main() {
    let counter = Arc::new(Mutex::new(0));

    let counter_clone = Arc::clone(&counter);
    let handle = thread::spawn(move || {

        let mut counter = counter_clone.lock().unwrap();
        println!("In thread: counter = {}", *counter);
        *counter += 1;
        println!("In thread after modification: counter = {}", *counter);
    });

    handle.join().unwrap();

    println!("Counter: {}", *counter.lock().unwrap());
}