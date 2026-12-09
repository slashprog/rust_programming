fn testfn(s: String) {
    println!("s = {}", s);
}


fn square(x: i32) -> i32 {
    x*x
}

fn main() {
    let a = String::from("hello, world");

    println!("In main: a = {}", a);
    
    testfn(a);
    
    // println!("In main: a = {}", a); // This will cause a compile-time error.

    let n = 2;
    let r = square(n);

    println!("The square of {} is {}", n, r);
}