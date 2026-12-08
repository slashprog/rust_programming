fn main() {
    let x: u32 = 100;
    const MAX_POINTS: u32 = 100_000;

    println!("The value of x is: {}", x);
    println!("The value of MAX_POINTS is: {}", MAX_POINTS);

    let x = 200; // Shadowing the previous value of x
    println!("The value of x after shadowing is: {}", x);

    {
        const MAX_POINTS: u32 = 200_000; // Shadowing the previous value of MAX_POINTS - Error!
        println!("The value of MAX_POINTS after shadowing is: {}", MAX_POINTS);
    }

    println!("The value of MAX_POINTS in the outer scope is: {}", MAX_POINTS);
}