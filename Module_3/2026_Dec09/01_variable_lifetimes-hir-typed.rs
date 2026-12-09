extern crate std;
#[attr = PreludeImport]
use ::std::prelude::rust_2015::*;
fn main() ({
    let mut s =
        ((String::from as
                fn(&str) -> String {<String as From<&str>>::from})(("hello" as
                &str)) as String);
    //    │                                    s scope
    //    ├───────────────────────────────────────┐
    //    ↓                                       │
    let r1 = (&(s as String) as &String); // immutable borrow starts      │
    //    ├────────────────────────────┐          │
    let r2 =
        (&(s as String) as &String); // another immutable │          │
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
    ({
        ((::std::io::_print as
                for<'a> fn(Arguments<'a>) {std::io::_print})(({
                super let args =
                    (((&(r1 as &String) as &&String),
                        (&(r2 as &String) as &&String)) as (&&String, &&String));
                super let args =
                    ([((format_argument::new_display as
                                    for<'a> fn(&'a &String) -> core::fmt::rt::Argument<'a> {core::fmt::rt::Argument::<'_>::new_display::<&String>})(((args
                                        as (&&String, &&String)).0 as &&String)) as
                                core::fmt::rt::Argument<'_>),
                            ((format_argument::new_display as
                                    for<'a> fn(&'a &String) -> core::fmt::rt::Argument<'a> {core::fmt::rt::Argument::<'_>::new_display::<&String>})(((args
                                        as (&&String, &&String)).1 as &&String)) as
                                core::fmt::rt::Argument<'_>)] as
                        [core::fmt::rt::Argument<'_>; 2]);
                (unsafe {
                    ((format_arguments::new as
                            unsafe fn(&[u8; 7], &[core::fmt::rt::Argument<'_>; 2]) -> Arguments<'_> {Arguments::<'_>::new::<7, 2>})((b"\xc0\x01 \xc0\x01\n\x00"
                            as &[u8; 7]),
                        (&(args as [core::fmt::rt::Argument<'_>; 2]) as
                            &[core::fmt::rt::Argument<'_>; 2])) as Arguments<'_>)
                } as Arguments<'_>)
            } as Arguments<'_>)) as ());
    } as ());
    let r3 = (&mut (s as String) as &mut String);
    ((r3 as &mut String).push_str((" world" as &str)) as ());
    ({
        ((::std::io::_print as
                for<'a> fn(Arguments<'a>) {std::io::_print})(({
                super let args =
                    (((&(r3 as &mut String) as &&mut String),) as
                        (&&mut String,));
                super let args =
                    ([((format_argument::new_display as
                                    for<'a> fn(&'a &mut String) -> core::fmt::rt::Argument<'a> {core::fmt::rt::Argument::<'_>::new_display::<&mut String>})(((args
                                        as (&&mut String,)).0 as &&mut String)) as
                                core::fmt::rt::Argument<'_>)] as
                        [core::fmt::rt::Argument<'_>; 1]);
                (unsafe {
                    ((format_arguments::new as
                            unsafe fn(&[u8; 4], &[core::fmt::rt::Argument<'_>; 1]) -> Arguments<'_> {Arguments::<'_>::new::<4, 1>})((b"\xc0\x01\n\x00"
                            as &[u8; 4]),
                        (&(args as [core::fmt::rt::Argument<'_>; 1]) as
                            &[core::fmt::rt::Argument<'_>; 1])) as Arguments<'_>)
                } as Arguments<'_>)
            } as Arguments<'_>)) as ());
    } as ());
} as ())
