use std::io;

fn main() {
    let mut input = String::new();
    
    println!("Length of input string: {}, address = {:p}", input.len(), &input);

    println!("Enter your name:");
    let result = io::stdin().read_line(&mut input);
    match result {
        Ok(x) => println!("No errors: {}", x),
        Err(s) => println!("Error: {}", s)
    }
    
    println!("Length of input string: {}, address = {:p}", input.len(), &input);

    println!("Hello, {}!", input.trim());  // trim() removes newline
    eprintln!("Welcome to Rust programming (stderr)!");
}