use std::cell::Cell;

struct SomeStruct {
    regular_field: u8,
    special_field: Cell<u8>,
}

fn main() {
    let my_struct = SomeStruct {
        regular_field: 0,
        special_field: Cell::new(1),
    };

    let new_value = 100;
    my_struct.special_field.set(new_value);
    println!("Updated special_field: {}", my_struct.special_field.get());
    my_struct.special_field.set(200);
    println!("Updated special_field again: {}", my_struct.special_field.get());
    println!("Regular field: {}", my_struct.regular_field);
}