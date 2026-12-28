//! Measures, with great precision, how long it takes to do nothing.

use std::time::Instant;

fn main() {
    let start = Instant::now();
    let backends = flamars::backends().len();
    println!("{backends} backends did nothing in {:?}", start.elapsed());
}
