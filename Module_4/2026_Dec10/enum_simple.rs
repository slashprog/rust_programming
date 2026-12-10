enum Month {
    January(i32),
    February(i32),
    March(i32),
    April(i32),
    May(i32),
    June(i32),
    July(i32),
    August(i32),
    September(i32),
    October(i32),
    November(i32),
    December(i32),
}

fn main() {

    let m = Month::January(31);
    m.validate(); // valid.
    
    let m = Month::February(30);
    m.validate(); // invalid.


}