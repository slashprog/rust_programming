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

impl Month {
    fn valid(&self) -> bool {
        match self {
            Month::January(day) => { *day > 0 && *day <= 31 },
            Month::February(day) => { *day > 0 && *day <= 28 },
            Month::March(day) => { *day > 0 && *day <= 31},
            Month::April(day) => { *day > 0 && *day <= 30},
            _ => { false }
        }
    }

}

fn main() {

    let m = Month::January(34);
    if m.valid() {
        println!("Valid date");
    } else {
        println!("Invalid date");
    }
    
}

// Builtin Enums: Option, Result

