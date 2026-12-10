fn big<'x>(a: &'x str, b: &'x str) -> &'x str {
    if a.len() > b.len() {
        a
    } else {
        b
    }
}

fn main() {
    let s1 = "hello";
    let s2 = "test123";

    let r = big(s1, s2);
    println!("big = {}", r);
    
}