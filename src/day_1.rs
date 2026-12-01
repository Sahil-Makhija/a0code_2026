use std::collections::HashMap;

use a0code_2026::extract_nums;

pub fn product_of_top3_frequent(input_file_path: &str) -> isize {
    let nums: Vec<isize> = extract_nums(input_file_path);
    if nums.is_empty() {
        return 0;
    }
    let mut product = 1;

    let mut dict: HashMap<isize, usize> = HashMap::new();
    for num in nums {
        *dict.entry(num).or_insert(0) += 1;
    }

    let mut nums: Vec<(isize, usize)> = dict.into_iter().collect();
    nums.sort_by(|a, b| b.1.cmp(&a.1));

    // println!("{nums:?}");

    let nums: Vec<(isize, usize)> = nums.into_iter().take(3).collect();
    for n in nums {
        product *= n.0
    }

    product
}

pub fn product_of_least3_frequent(input_file_path: &str) -> isize {
    let nums: Vec<isize> = extract_nums(input_file_path);
    if nums.is_empty() {
        return 0;
    }
    let mut product = 1;

    let mut dict: HashMap<isize, usize> = HashMap::new();
    for num in nums {
        *dict.entry(num).or_insert(0) += 1;
    }

    let mut nums: Vec<(isize, usize)> = dict.into_iter().collect();
    nums.sort_by(|a, b| a.1.cmp(&b.1));

    // println!("{nums:?}");

    let nums: Vec<(isize, usize)> = nums.into_iter().take(3).collect();
    for n in nums {
        product *= n.0
    }

    product
}
