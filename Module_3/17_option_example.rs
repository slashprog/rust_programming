fn main() {
    let v = vec![23, 56, 44, 55];
    let element = v.get(10); // This returns None

//    let x = element * 3;


//   println!("Element: {:?}", element);

    match element {
        Some(value) => println!("Found: {}", value),
        None => println!("Nothing at that index!"),
    }
}