fn main() {
    let age = 74;

    let greeting = if age < 18 {
        "Hello, young one!"
    } else if age < 65 {
        "Hello, adult!"
    } else {
        "Hello, senior!"
    }; // NOTE: all blocks must return a value of the same type.

    println!("greeting = {}", greeting);
}