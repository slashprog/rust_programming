fn main() {
    let mut a = String::from("Hello, world");
    let mut a1 = String::from("this is a test string");

    // let b = &a; // Immutable borrow

    let b = &mut a; // Mutable borrow, but b is still immutable
    // because, b cannot re-assigned
    // It is an immutable reference to a mutable borrow.


    println!("b = {}", b);
    b.push_str(", modified from 'b'");

    println!("b = {}", b);

    println!("a = {}", a);

   // b = &mut a1;

   // println!("b = {}", b);


}
// Mutable borrow can only be created on mutable variable
// If the reference is immutable and uses a mutable borrow, 
// It cannot be reassigned to borrow from another variable in its lifetime.
