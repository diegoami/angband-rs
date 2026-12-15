//! The scripted frontend's binary shell. P9.11 implements the actual driver.

fn main() {
    eprintln!(
        "{} headless: the driver is implemented in M9 (P9.11)",
        angband::VERSION_NAME
    );
    std::process::exit(2);
}
