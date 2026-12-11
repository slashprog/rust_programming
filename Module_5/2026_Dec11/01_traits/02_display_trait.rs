
use std::fmt::{Display, Formatter, Error};

struct User<'a> {
    name: &'a str,
    role: &'a str,
}

impl<'a> Display for User<'a> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), Error> {
        write!(f, "User {{ name: {}, role: {} }}", self.name, self.role)
    }
}

fn main() {
    
    let u = User {name: "John", role: "Developer"};

    println!("u = {}", u);

}