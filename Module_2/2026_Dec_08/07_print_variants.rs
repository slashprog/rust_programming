fn main() {
    println!("This is a simple println example in Rust.");
    print!("This is a simple print example in Rust.");
    println!("This is another println example in Rust.");

    eprintln!("This is an error message printed to stderr.");
    eprint!("This is an error message printed to stderr without a newline.");

    panic!("This is a panic message to demonstrate panic behavior in Rust.");
}