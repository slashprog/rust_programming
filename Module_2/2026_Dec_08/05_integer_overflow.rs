fn main() {
    let mut x: u8 = 255; // Maximum value for u8

    // x += 1; // This will cause an integer overflow
    x = x.wrapping_add(1); // This will wrap around to 0 instead of causing a panic

    println!("The value of x after overflow is: {}", x); // This will print 0 due to wrapping behavior

}