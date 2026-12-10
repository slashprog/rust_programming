enum Move {
    Left(i32),
    Right(i32),
    Forward(i32),
    Backward(i32),
}

fn main() {
    let pos1 = Move::Left(3);
//    let pos2 = Move::Forward;

    match pos1 {
        Move::Left(x) => { println!("Player moved left by {} steps", x); },
        Move::Right(x) => { println!("Player moved to right: {} steps", x); },
        Move::Forward(x) => { println!("Player moved forward..."); },
        Move::Backward(x) => { println!("Player moved backward..."); },
    }

}