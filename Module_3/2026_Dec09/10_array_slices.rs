fn main() {
    let mut arr = [11, 23, 56, 43, 28, 17, 86, 33, 16];

    let s1 = &mut arr[1..3];
    let s2 = &mut arr[4..7];   

    println!("s1 = {:?}, s2 = {:?}", s1, s2);

}