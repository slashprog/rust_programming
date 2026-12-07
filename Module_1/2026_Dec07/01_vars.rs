fn main() {
    let x = 5; // The type of x is inferred to be i32
    println!("x = {}", x);

    let x = 10; // This creates a new variable x, shadowing the previous one
    println!("x = {}", x);

    let y = x; // This assignment creates a copy of the value of x, since i32 implements the Copy trait

    println!("x = {}, y = {}", x, y);
    
    let y = y + 5; // This creates a new variable y, shadowing the previous one
    println!("x = {}, y = {}", x, y);
}