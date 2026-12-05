use aoc::{read_lines};
use std::{collections::{HashSet, VecDeque}, path::{Path, PathBuf}};

#[derive(Debug, Clone)]
enum Operation {
    Multiply(u32),
    Divide(u32),
    Replace(String, String),
    Octal,
    Backspace,
    Append(String),
}

fn parse_input(line: &str) -> Vec<Operation> {
    line.split_whitespace()
        .map(|raw| {
            // Strip outer '[' and ']' once for all tokens
            let inner = raw
                .strip_prefix('[')
                .and_then(|s| s.strip_suffix(']'))
                .expect("expected brackets around operation");

            if let Some(val) = inner.strip_prefix('*') {
                Operation::Multiply(val.parse().unwrap())
            } else if let Some(val) = inner.strip_prefix('/') {
                Operation::Divide(val.parse().unwrap())
            } else if let Some((a, b)) = inner.split_once("->") {
                Operation::Replace(a.to_string(), b.to_string())
            } else {
                match inner {
                    "oct" => Operation::Octal,
                    "bksp" => Operation::Backspace,
                    num => Operation::Append(num.to_string()),
                }
            }
        })
        .collect()
}

// This turned out to be quite useless. Was scared about the gold task. Improves the efficiency a little
fn get_valid_operations(val: u32, operations: &[Operation]) -> Vec<Operation> { 
    
    let mut valid_operations = operations.to_owned();

    valid_operations.retain(|v| {
        if let Operation::Replace(a, _) = v {
            val.to_string().contains(a)
        } else {
            true
        }
    });

    if val == 0 {
        valid_operations
            .retain(|v| matches!(v, Operation::Append(_)) || matches!(v, Operation::Replace(_, _)));
    }

    valid_operations
}

fn perform_operation(val: u32, operation: Operation) -> u32{
    
    let output: u32 = match operation {
        Operation::Append(a) => {
            if val == 0 {
                a.parse().unwrap()
            } else {
                let mut val_copy = val.to_string();
                val_copy.push_str(&a);
                val_copy.parse().unwrap()
            }
            
        },
        Operation::Multiply(a) => val * a,
        Operation::Divide(a) => val.div_euclid(a),
        Operation::Replace(a, b) => val.to_string().replace(&a, &b).parse().unwrap(),
        Operation::Octal => format!("{val:o}").parse().expect("Octal operator failed"),
        Operation::Backspace => {
            if val < 10 {
                0
            } else {
                let mut val_copy = val.to_string();
                val_copy.pop();
                val_copy.parse().unwrap()
            }
            
        },
    };
    // Check for the gold task
    if output > 9999 {
        val
    } else {
        output
    }

    
}


fn breadth_first_search(val: u32, operations: &[Operation], visited: &mut HashSet<u32>, depth: usize) {
    
    let mut queue: VecDeque<u32> = VecDeque::new();
    queue.push_back(val);
    for _d in 0..depth {
        let mut next_queue: VecDeque<u32> = VecDeque::new();

        for node in queue {
            let valid_operations = get_valid_operations(node, operations);
            for operation in valid_operations {
                let output = perform_operation(node, operation);
                if visited.insert(output) {
                    next_queue.push_back(output);
                    
                }
            }
        }
        queue = next_queue
    }
}

fn silver(path: &PathBuf) {
    let lines = read_lines(path);
    let val = 0;
    let operations = parse_input(&lines[0]);

    let mut visited: HashSet<u32> = HashSet::new();
    visited.insert(val);

    let max_depth: usize = 3;
    
    breadth_first_search(val, &operations, &mut visited, max_depth);

    let mut result: u32 = 0;
    for key in visited.into_iter() {
        
        result += key
    }

    println!("{result}")
}

fn gold(path: &PathBuf) {
    let lines = read_lines(path);
    let val = 0;
    let operations = parse_input(&lines[0]);

    let mut visited: HashSet<u32> = HashSet::new();
    visited.insert(val);

    let max_depth: usize = 999;
    
    breadth_first_search(val, &operations, &mut visited, max_depth);

    let mut result: u32 = 0;
    for key in visited.into_iter() {
        
        result += key
    }

    println!("{result}")
}

fn main() {
    let use_test = std::env::args().nth(1).as_deref() == Some("test");
    let filename = if use_test { "test.txt" } else { "input.txt" };
    let path = Path::new(file!()).parent().unwrap().join(filename);
    println!("{:?}", path);
    silver(&path);
    gold(&path);
}