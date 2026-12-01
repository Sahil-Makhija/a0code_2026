use std::println;

use crate::day_1::{product_of_least3_frequent, product_of_top3_frequent};

pub mod day_1;
fn main() {
    println!("Hello, world!");
    println!(
        "Day 1 Problem 1 Answer : {}",
        product_of_top3_frequent("inputs/day_1.txt")
    );
    println!(
        "Day 1 Problem 2 Answer : {}",
        product_of_least3_frequent("inputs/day_1.txt")
    );
}
