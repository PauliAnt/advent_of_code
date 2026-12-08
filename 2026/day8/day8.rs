use aoc::read_lines;
use std::path::{Path, PathBuf};

// Recursive search with zero string manipulation
// Make folds based on the indeces where the folds would happen
// Calculate relative position in that fold
// Translate to real index
// Repeat until index that can be used to seed string

#[derive(Debug)]
struct Password {
    seed: String,
    start: usize,
    length: usize,
}

fn parse_data(path: &PathBuf) -> Password {
    let lines = read_lines(path);
    Password {
        seed: lines[0].strip_prefix("Seed: ").unwrap().to_string(),
        start: lines[1]
            .strip_prefix("Password start: ")
            .unwrap()
            .parse()
            .unwrap(),
        length: lines[2]
            .strip_prefix("Password length: ")
            .unwrap()
            .parse()
            .unwrap(),
    }
}

fn make_folds(password: &Password) -> Vec<usize> {
    let mut ii = 0usize;
    let mut n = password.seed.len();
    let mut folds = Vec::new();
    folds.push(n);
    while n < password.start + password.length {
        ii += 1;
        n += ii;
        folds.push(n);
    }
    folds
}

fn recursive_fold_search(index: usize, folds: &Vec<usize>) -> usize {
    let mut ii = 0;
    let (fold_ii, fold_start) = loop {
        if folds[ii] > index {
            if ii == 0 {
                return index;
            } else {
                break (ii - 1, folds[ii - 1]);
            }
        }
        ii += 1;
    };

    let rel_index = index - fold_start;

    recursive_fold_search(2 * fold_ii - rel_index, folds)
}

fn find_passphrase(password: &Password, folds: &Vec<usize>) -> String {
    let mut passphrase = "".to_string();
    let seed_bytes = password.seed.to_string().into_bytes();
    for index in password.start - 1..password.start + password.length - 1 {
        let seed_index = recursive_fold_search(index, folds);
        passphrase.push(seed_bytes[seed_index] as char);
    }
    passphrase
}

fn silver(path: &PathBuf) {
    let password = parse_data(path);
    let folds = make_folds(&password);
    let passphrase = find_passphrase(&password, &folds);
    println!("{passphrase}",)
}

fn gold(path: &PathBuf) {
    let mut password = parse_data(path);
    password.start += 100000000000000;
    let folds = make_folds(&password);
    let passphrase = find_passphrase(&password, &folds);
    println!("{passphrase}",)
}

fn main() {
    let use_test = std::env::args().nth(1).as_deref() == Some("test");
    let filename = if use_test { "test.txt" } else { "input.txt" };
    let path = Path::new(file!()).parent().unwrap().join(filename);
    println!("{:?}", path);
    silver(&path);
    gold(&path);
}
