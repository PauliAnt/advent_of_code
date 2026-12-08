use aoc::read_lines;
use nalgebra::{DMatrix, RowDVector};
use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
};

#[derive(Debug)]
enum Instruction {
    Location(i32, i32),
    Distance(String, i32, i32),
    Between(String, String),
}

fn get_instructions(path: &PathBuf) -> (Vec<String>, HashMap<String, Vec<Instruction>>) {
    let lines = read_lines(path);

    let mut nodes: HashSet<String> = HashSet::new();
    let mut instructions: HashMap<String, Vec<Instruction>> = HashMap::new();

    for line in lines {
        let (node_id, inst) = line.split_once(" is ").unwrap();
        nodes.insert(node_id.to_string());

        if let Some((dist, node_a)) = inst.split_once(" from ") {
            nodes.insert(node_a.to_string());
            let (a_str, b_str) = dist.split_once(',').unwrap();
            let a: i32 = a_str.parse().unwrap();
            let b: i32 = b_str.parse().unwrap();

            instructions
                .entry(node_id.to_string())
                .or_default()
                .push(Instruction::Distance(node_a.to_string(), a, b));
        } else if let Some((node_a_raw, node_b)) = inst.split_once(" and ") {
            let node_a = node_a_raw.strip_prefix("between ").unwrap();
            nodes.insert(node_a.to_string());
            nodes.insert(node_b.to_string());

            instructions
                .entry(node_id.to_string())
                .or_default()
                .push(Instruction::Between(node_a.to_string(), node_b.to_string()));
        } else if let Some(location) = inst.strip_prefix("at ") {
            let (a, b) = location.split_once(',').unwrap();
            instructions
                .entry(node_id.to_string())
                .or_default()
                .push(Instruction::Location(
                    a.parse().unwrap(),
                    b.parse().unwrap(),
                ));
        }
    }

    let mut nodes = nodes.iter().cloned().collect::<Vec<String>>();
    nodes.sort();
    (nodes, instructions)
}

fn matrix_solve(
    nodes: &[String],
    instructions: HashMap<String, Vec<Instruction>>,
) -> DMatrix<f64> {
    let n = nodes.len();
    let mut a_rows: Vec<RowDVector<f64>> = Vec::new();
    let mut d_rows: Vec<RowDVector<f64>> = Vec::new();
    for (ii, node) in nodes.iter().enumerate() {
        if let Some(node_instructions) = instructions.get(node) {
            for instruction in node_instructions {
                let mut row = RowDVector::<f64>::zeros(n);
                row[ii] = 1.0;
                let mut d_row = RowDVector::<f64>::zeros(2);
                match instruction {
                    Instruction::Location(a, b) => {
                        d_row[0] = *a as f64;
                        d_row[1] = *b as f64;
                    }
                    Instruction::Distance(node_a, a, b) => {
                        let jj = nodes.iter().position(|v| v == node_a).unwrap();
                        row[jj] = -1.0;
                        d_row[0] = *a as f64;
                        d_row[1] = *b as f64;
                    }
                    Instruction::Between(node_a, node_b) => {
                        let jj = nodes.iter().position(|v| v == node_a).unwrap();
                        let kk = nodes.iter().position(|v| v == node_b).unwrap();
                        row[jj] = -0.5;
                        row[kk] = -0.5;
                    }
                }
                a_rows.push(row);
                d_rows.push(d_row);
            }
        }
    }
    let a = DMatrix::from_rows(&a_rows);
    let y = DMatrix::from_rows(&d_rows);

    let svd = a.clone().svd(true, true);
    
    svd.solve(&y, f64::EPSILON * 9.0).expect("SVD solve failed")
}

fn silver_gold(path: &PathBuf) {
    let (nodes, instructions) = get_instructions(path);
    let locations = matrix_solve(&nodes, instructions);
    for (row, node_ii) in locations
        .row_iter()
        .zip(&nodes)
        .filter(|(_, node)| node == &"SHOVEL" || node == &"X")
    {
        print!("{node_ii} {row}")
    }
}

fn main() {
    let use_test = std::env::args().nth(1).as_deref() == Some("test");
    let filename = if use_test { "test.txt" } else { "input.txt" };
    let path = Path::new(file!()).parent().unwrap().join(filename);
    println!("{:?}", path);
    silver_gold(&path);
}
