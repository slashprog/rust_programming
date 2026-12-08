fn main()
{
    let mut x: i32 = 100;

    //let y: u32 = 200;
    let y = 23.45;
    
    println!("The value of x is: {}", x);

    // x = 200.56;  // This line would cause a compile-time error because x is of type i32 and cannot be assigned a floating-point value.
    x = y as i32; // This line is valid because we are casting y (u32) to i32 before assigning it to x.
    // x = (int)y;  // This is what you'd do in C/C++, but Rust uses the `as` keyword for casting.

    println!("The value of x after mutation is: {}", x);

}