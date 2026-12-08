fn main() {

    let x: u8 = 5;

    {
        let x: u8 = x + 10;
        let y: u8 = 100;
        println!("The value of x in the inner scope is: {}", x);
        println!("The value of y in the inner scope is: {}", y);
    }

    println!("The value of x in the outer scope is: {}", x);
    println!("The value of y in the outer scope is: {}", y); // This line will cause a compile-time error because y is not in scope here.


}