fn check_status(status: i32) -> Option<String> {
    if status == 1 {
        return Some(String::from("Connected"));
    } else if status == 2 {
        return Some(String::from("Disconnected"));
    } else {
        return None;
    }
}

fn main() {
    
    let status = check_status(1);
    if let Some(s) = status {
        println!("Status = {}", s);
    }
    
    //match status {
    //    Some(s) => println!("Status = {}", s),
    //    None => println!("Invalid status")
    //}
   // println!("Status: {:?}", status);
    
}