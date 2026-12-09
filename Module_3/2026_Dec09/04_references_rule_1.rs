fn main() {
    let mut s = String::from("Hello, world");


    // Rule 1: We can have as many immutable borrows as possible to a variable.
    let a = &s;
    let b = &s;
    let c = &s;

    println!("a = {}, b = {}, c = {}", a, b, c);

    s.push_str(", mutated via 's' (owner)");
    println!("s = {}", s);

    println!("a = {}, b = {}, c = {}", a, b, c);

}