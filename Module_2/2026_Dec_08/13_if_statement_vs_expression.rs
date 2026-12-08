fn main() {
    let x = 3;

//    if x > 5 {
//        println!("x is greater than 5");
//    } else {
//        println!("x is less than or equal to 5");
//    }

    let result = if x > 5 {
        "greater than 5"
    } else {  // NOTE: The 'else' block is required here because the 'if' expression must return a value in all cases. 
        "less than or equal to 5"
    };

    println!("result = {}", result);

    if x > 5 {
        println!("x is greater than 5");
    }

}