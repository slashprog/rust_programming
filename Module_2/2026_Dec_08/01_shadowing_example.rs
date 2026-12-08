fn main() {
    let s = String::from("Hello, world.     ");
    let s = s.trim().len();
    println!("s = '{}'", s);
}