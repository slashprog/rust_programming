fn main() {
    let a = String::from("Hello, world");
    let a1 = String::from("another string");

    let b = &a; // b here is a borrowed reference to a
    //let c = &b;
    //let d = &c;

    println!("a = {}, b = {}", a, b);
   // println!("c = {}, d = {}", c, d);

   b = &a1;
   println!("b = {}", b);

}