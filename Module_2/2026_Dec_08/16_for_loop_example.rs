fn main() {
    let arr = [10, 24, 56, 32, 89];

    let s = "Hello, world!";

    for el in arr {
        println!("el = {}", el);
    }

    for (i, el) in arr.iter().enumerate() {
        println!("i = {}, el = {}", i, el);
    }

    for ch in s.chars() {
        println!("ch = {}", ch);
    }

    for i in 1..5 {
        println!("i = {}", i);
    }

    for i in 1..=5 {
        println!("i = {}", i);
    }
    println!("-----------------------------");

    for i in (1..5).rev() {
        println!("i = {}", i);
    }

}
