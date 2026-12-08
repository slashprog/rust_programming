fn get_length(x: String) -> usize {
    x.len()
}

fn get_length2(x: String) -> (usize, String) {
    (x.len(), x)
}

fn getlength3(x: &String) -> usize { // Here, &String is a borrowing reference to the String, which means that the function can read the value of the String without taking ownership of it. This allows the original String to be used after the function call.
    x.len()
}

fn main() {
    let s = String::from("hello");
    
    //let (length, s) = get_length2(s);
    let length = getlength3(&s); // passing the reference of s to the function


    println!("The length of the string is: {}", length);
    println!("The value of s is: {}", s);

}