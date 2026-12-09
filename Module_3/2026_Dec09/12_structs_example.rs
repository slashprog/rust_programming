struct User {
    name: String,
    email: String,
    sign_in_count: u32,
    active: bool,
}

#[derive(Debug)]
struct Point(i32, i32);

fn new(name: &str, email: &str, sign_in_count: u32. active: bool) -> Self {
        return User {
            name: String::from(name),
            email: String::from(email),
            sign_in_count: sign_in_count,
            active: active 
        }
}

fn main() {
    let user = User {
        name: String::from("Chandrashekar Babu"),
        email: String::from("training@chandrashekar.info"),
        sign_in_count: 5,
        active: true
    };

    println!("user.name = {}", user.name);
    println!("user.active = {}", user.active);

 //   let user2 = User {};

 //   user2.name = "John Doe";

 //   println!("user2.name = {}", user2.name);

    let p1 = Point(10, 20);
    let p2 = Point(62, 12);

    println!("p1 = {:?}", p1);
    println!("p2 = {:?}", p2);

    let u3 = new("John", "john@gmail.com", 5, true);

    println!("u3 = {:?}", u3);
}