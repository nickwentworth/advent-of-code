pub mod grid;
pub mod vec;

use std::fmt::Display;

pub fn print_day(day: u32, output: (impl Display, impl Display)) {
    println!("===== Day {day:02} =====");
    println!("[A] {}", output.0);
    println!("[B] {}", output.1);
}
