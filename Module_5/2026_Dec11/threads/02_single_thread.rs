use std::thread;

fn main() {
    let mut msg = String::from("Hello");

    let handle = thread::spawn(move || {

        println!("In thread: msg = {}", msg);
        msg.push_str(", world!");
        println!("In thread after modification: msg = {}", msg);
    });

    handle.join().unwrap();

    println!("Message: {}", msg);
}