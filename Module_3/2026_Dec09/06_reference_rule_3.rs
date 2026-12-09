fn main() {
    let mut s = String::from("Hello, world");

    let a = &mut s;
    println!("a = {}", a);

    let b = &s;

    println!("b = {}", b);

}