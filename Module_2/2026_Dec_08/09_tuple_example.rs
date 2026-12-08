fn main() {
    let mut x = (10, 20.45, "hello"); // A tuple is a heterogeneous collection of values of different types

    // let x: (i32, f64, &str) = (10, 20.45, "hello"); // Explicitly specifying the types of the tuple elements

    println!("The value of x is: {0:?}", x); // Using {:?} to print the entire tuple

    println!("The first element of the tuple is: {}", x.0); // Accessing the first element of the tuple
    println!("The second element of the tuple is: {}", x.1); // Accessing the second element of the tuple
    println!("The third element of the tuple is: {}", x.2); // Accessing the third element of the tuple

    x.0 = 100; // Mutating the first element of the tuple
    println!("The value of x after mutation is: {0:?}", x); // Printing the entire tuple after mutation

    x.1 = 123;
    println!("The value of x after mutation is: {0:?}", x); // Printing the entire tuple after mutation


}