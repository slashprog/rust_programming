struct User<'a> {
    name: &'a str,
    age: u8
}

fn main() {
    let mut u = User {name: "John", age: 25};

    println!("name = {}, age = {}", u.name, u.age);
    

    let n = String::from("Sam");
    u.name = &n;
    
    println!("name = {}, age = {}", u.name, u.age);

    {
        let s = "Smith";
        u.name = s;
    }

    println!("name = {}, age = {}", u.name, u.age);
    println!("s = {}", s);
   

    //let a = String::from("Hello");
    //let b = &a; // b is borrowed reference of a
    //let c = &b; // c is another borrowed reference of a

}
