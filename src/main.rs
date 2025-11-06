// A simple demo of the RAPL library.
// This program implements an integer counter that can be incremented or decremented.

use rapl::*;

fn main() -> Result<(), String> {
    let mut counter = 0;

    run(&mut counter, "> ", |state, line| match line.trim() {
        "+" => {
            *state += 1;
            ok()
        }
        "-" => {
            *state -= 1;
            ok()
        }
        "exit" => exit(),
        _ => {
            println!("Counter: {}", state);
            ok()
        }
    })
    .map_err(|e: Error<String>| format!("Error: {:?}", e))
}
