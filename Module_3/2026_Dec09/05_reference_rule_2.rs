fn main() {
    let mut s = String::from("Hello, world");


    // Rule 2: You cannot apply more than one mutable borrow to a variable at a given time.
    let a = &mut s; // Mutable borrow
    let b = &mut s;

    println!("a = {}", a);
    println!("b = {}", b);

    // println!("a = {}, s = {}", a, &mut s);
    //println!("a = {}", a);
    //println!("s = {}", s);

}