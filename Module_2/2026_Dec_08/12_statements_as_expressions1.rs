fn main() {
    let x = {
        let y = 1;
        y + 1
    };
    println!("x = {}", x);
    println!("The value of y is: {}", y);

    let result = if x > 3 {
        let z = 100;
        println!("The value of x is greater than 3: {}, z = {}", x, z);
        "greater than 3"
    } else {
        println!("The value of x is less than or equal to 3: {}", x);
        "less than or equal to 3"
    };

    println!("result = {}", result);
}