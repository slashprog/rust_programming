
struct User<'a> {
    name: &'a str,
    role: &'a str,
}

impl Display for User {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        
    }
}

fn main() {
    
    let u = User {name: "John", role: "Developer"};

    println!("u = {}", u);

}