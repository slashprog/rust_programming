#![feature(prelude_import)]
#![no_std]
extern crate std;
#[prelude_import]
use ::std::prelude::rust_2015::*;
fn main() {
    let mut s = String::from("hello");
    //    │                                    s scope
    //    ├───────────────────────────────────────┐
    //    ↓                                       │
    let r1 = &s; // immutable borrow starts      │
    //    ├────────────────────────────┐          │
    let r2 = &s; // another immutable │          │
    //    ├───────────────────────┐    │          │
    // │    │          │
    //    └───────────────────────┴────┘          │
    // immutable borrows end here                 │
    //                                            │
    // mutable borrow starts    │
    //    ├───────────────────────────────┐       │
    //           │       │
    //                                    │       │
    //            │       │
    //    └───────────────────────────────┘       │
    // mutable borrow ends here                   │
    //                                            │
    // ←───────────────────────────────────────────┘
    // s dropped here
    { ::std::io::_print(format_args!("{0} {1}\n", r1, r2)); };
    let r3 = &mut s;
    r3.push_str(" world");
    { ::std::io::_print(format_args!("{0}\n", r3)); };
}
