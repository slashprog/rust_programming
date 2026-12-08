fn main() {
    let mut s = String::from("Hello, world!");
    let r = s.clone();
    
    println!("r = {}", r);

    //s = r.clone();

    println!("s = {}", s);

    println!("r = {}", r);
}
