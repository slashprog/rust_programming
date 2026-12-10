// #[derive(Debug)]
enum Message {
    Quit,                      // Unit struct
    Move { x: i32, y: i32},    // Named Struct
    Write(String),             // Tuple Struct
    ChangeColor(i32, i32, i32) // Tuple Struct
}

// struct Quit;
// struct Move {
//     x: i32,
//     y: i32
// }
// struct Write(String);


impl Message {
    fn invoke(&self) {
        match self {
            Message::Quit => { println!("Quitting..."); }
            Message::Move {x: a, y: b} => { println!("Moving to {}, {}", a, b); }
            Message::ChangeColor(r, g, b) => { println!("Changing color to {}, {}, {}", r, g, b); }
            Message::Write(msg) => { println!("Writing message: {}", msg); }
        }
    }
}

fn process_message(m: Message) {
    m.invoke();
}

fn main() {

    let m = Message::Quit;
    process_message(m);

    let m = Message::Move {x: 10, y: 20};
    process_message(m);

    let m = Message::Write(String::from("Hello!"));
    process_message(m);

    let m = Message::ChangeColor(35, 42, 67);
    process_message(m);

    process_message(Message::Quit);
    process_message(Message::Move {x: 20, y: 56});
    process_message(Message::Write(String::from("Test message")));

}