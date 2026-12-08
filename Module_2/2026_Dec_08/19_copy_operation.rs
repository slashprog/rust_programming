fn main() {
    let mut x = [10, 20, 30, 40];
    let y = x; // Arrays are also copied by value, so y is a copy of x

    println!("x = {:?}, y = {:?}", x, y);

    x[0] += 5;

    println!("x = {:?}, y = {:?}", x, y);

}