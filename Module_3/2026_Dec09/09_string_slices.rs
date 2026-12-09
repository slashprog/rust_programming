fn type_of<T>(_: &T) -> &str {
    std::any::type_name::<T>()
}

fn main() {
    let s1 = String::from("Hello, world");
    let s2 = "This is another string";

    println!("Type of s1 = {}", type_of(&s1));
    println!("Type of s2 = {}", type_of(&s2));

    let mut s3 = String::from("Hello, ");

    s3.push_str("world!");

}