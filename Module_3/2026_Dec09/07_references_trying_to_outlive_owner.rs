fn get_message() -> &String {
    let s = String::from("Hello, world");
    &s
}

fn main() {
    let r = get_message();

    println!("r = {}", r);
}