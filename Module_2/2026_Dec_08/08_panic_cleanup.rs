use std::panic;

fn my_custom_cleanup() {
    println!("Running custom cleanup logic before exiting!");
}

fn main() {
    // Register the custom panic hook
    panic::set_hook(Box::new(|panic_info| {
        my_custom_cleanup();
        
        // Optional: Inspect where the panic happened
        if let Some(location) = panic_info.location() {
            println!("Panicked in file '{}' at line {}", location.file(), location.line());
        }
    }));

    panic!("Something went wrong!");
}
