fn main() {
    let x: u16 = 5; // The type of x is inferred to be u16
    println!("x = {}", x);

    let x: f64 = 10.0; // This creates a new variable x, shadowing the previous one
    println!("x = {}", x);

}