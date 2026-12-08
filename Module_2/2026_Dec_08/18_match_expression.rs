fn main() {
    let age = 15;

    let result = match age {
        1 => "You are 1 year old.",
        2 => "You are 2 years old.",
        10|11|12 => "You are 10, 11, or 12 years old.",
        3..=12 => "You are a child.",
        13..=19 => "You are a teenager.",
        20..=64 => "You are an adult.",
        _ => "You are a senior citizen.",
    };

    println!("result = {}", result);
}