use std::path::Path;

use aoc::read_lines;

fn get_order(nums: Vec<u32>) -> (Vec<usize>, Vec<usize>, Vec<u32>) {
    let unique_values: Vec<u32> = nums
        .windows(2)
        .filter(|win| win[0] != win[1])
        .map(|v| v[0])
        .collect();

    let mut counts: Vec<usize> = Vec::new();
    for value in &unique_values {
        counts.push(nums.iter().filter(|&v| v == value).count());
    }

    let order: Vec<usize> = (0..counts.len()).collect();

    (order, counts, unique_values)
}

fn silver() {
    let use_test = std::env::args().nth(1).as_deref() == Some("test");
    let filename = if use_test { "test.txt" } else { "input.txt" };
    let path  = Path::new(file!()).parent().unwrap().join(filename);
    let lines = read_lines(&path);

    let mut nums: Vec<u32> = lines.iter().map(|v| v.parse::<u32>().unwrap()).collect();
    nums.sort();
    let (mut order, counts, unique_values) = get_order(nums);
    order.sort_by(|&a, &b| counts[b].cmp(&counts[a]));

    let largest: Vec<u32> = order[0..3].iter().map(|&v| unique_values[v]).collect();
    let output = largest[0] * largest[1] * largest[2];

    println!("{:?}", output);
}

fn gold() {
    let use_test = std::env::args().nth(1).as_deref() == Some("test");
    let filename = if use_test { "test.txt" } else { "input.txt" };
    let path  = Path::new(file!()).parent().unwrap().join(filename);
    let lines = read_lines(&path);

    let mut nums: Vec<u32> = lines.iter().map(|v| v.parse::<u32>().unwrap()).collect();
    nums.sort();
    let (mut order, counts, unique_values) = get_order(nums);
    order.sort_by(|&a, &b| counts[a].cmp(&counts[b]));

    let smallest: Vec<u32> = order[0..3].iter().map(|&v| unique_values[v]).collect();
    let output = smallest[0] * smallest[1] * smallest[2];

    println!("{:?}", output);
}

fn main() {
    silver();
    gold();
}
