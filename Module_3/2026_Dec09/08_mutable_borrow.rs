fn main() {
    let mut s = String::from("Hello, ");

    let a = &mut s; // Mutable borrow

    a.push_str("world!");
    println!("a = {}", a);

    s.push_str(" Welcome to Rust!");
    println!("s = {}", s);


}