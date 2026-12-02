use std::println;

use crate::day_1::{product_of_least3_frequent, product_of_top3_frequent};
use crate::day_2::{part_1, part_2};

pub mod day_1;
pub mod day_2;

fn main() {
    println!("Hello, world!");
    println!(
        "Day 1 Part 1 Answer : {}",
        product_of_top3_frequent("inputs/day_1.txt")
    );
    println!(
        "Day 1 Part 2 Answer : {}",
        product_of_least3_frequent("inputs/day_1.txt")
    );

    println!("Day 2 Part 1 Answer : {}", part_1("inputs/day_2.txt"));

    println!("Day 2 Part 2 Answer : {}", part_2("inputs/day_2.txt"));
}
