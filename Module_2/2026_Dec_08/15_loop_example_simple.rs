fn main() {
    let mut x = 0;

    loop {
        println!("Counting: {}", x);
        x += 1;
        if x >= 5 {
           break;
        }
    }

    let y = loop {
        x += 1;
        if x >= 10 {
            break x * 2; // NOTE: The value of the loop expression is the value of the break statement.
        }
    };
    println!("y = {}", y);
    
}
