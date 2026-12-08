fn main() {
    let x: (i32, f64, u8) = (500, 6.4, 1);
    let (a, b, c) = x; // Destructuring the tuple into individual variables

    println!("a = {}, b = {}, c = {}", a, b, c);

    let (x, y, z) = (1, 2.0, 'a'); // Destructuring another tuple
    println!("x = {}, y = {}, z = {}", x, y, z);
}