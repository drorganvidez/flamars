use std::{io::Write, thread::sleep, time::Duration};

fn step(text: &str) {
    print!("   {text} ... ");
    let _ = std::io::stdout().flush();
    sleep(Duration::from_millis(700));
    println!("ok");
}

fn main() {
    println!("flamars {}\n", env!("CARGO_PKG_VERSION"));
    step("Negotiating with the borrow checker");
    for backend in flamars::backends() {
        step(&format!("Loading backend {}", backend.name()));
    }
    step("Rewriting the remaining Python in Rust");
    step("Checking the calendar");
    println!("\n   ¡INOCENTE, INOCENTE!\n");
    println!("   Today is 28 December, the Spanish April Fools' Day.");
    println!("   flamapy is still written in Python, and very happy about it.");
    println!("   https://www.flamapy.org\n");
}
