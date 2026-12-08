fn main() {
    let age = 0;

    match age {
        1 => println!("You are 1 year old."),
        2 => println!("You are 2 years old."),
        10|11|12 => {
            println!("You are 10, 11, or 12 years old.");
        },
        3..=12 => println!("You are a child."),
        13..=19 => println!("You are a teenager."),
        20..=64 => println!("You are an adult."),
        _ => println!("You are a senior citizen."),
    }

}