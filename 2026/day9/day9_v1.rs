use aoc::{parse_nums, read_lines};
use std::{collections::HashMap, path::{Path, PathBuf}};
use itertools::Itertools;

const DIRS: [(isize, isize); 4] = [
        (1, 0),  // 0: right
        (0, -1), // 1: up
        (-1, 0), // 2: left
        (0, 1),  // 3: down
    ];



#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Grid {
    width: usize,
    height: usize,
    data: Vec<u8>,
    mapping: HashMap<char, u8>,
}

impl Grid {
    fn new(width: usize, height: usize, fill: u8) -> Self {
        Self {
            width,
            height,
            mapping: HashMap::new(),
            data: vec![fill; width * height],
        }
    }



fn check_adjacent(&self, x: isize, y: isize) -> (u8, u8) {
    let mut hard_pipes = 0u8;
    let mut is_open = 0u8;

    for (side, (dx, dy)) in DIRS.iter().enumerate() {
        if let Some(val) = self.get(x + dx, y + dy) {
            let bitshift = (side + 2) % 4;
            if (((val >> bitshift) & 1)) == 1 {
                if val == 15 {
                    is_open |= 1 << side
                } else {
                    hard_pipes |= 1 << side
                }
            }
        }
    }

    (is_open, hard_pipes)
}

// fn check_adjacent(&self, x: isize, y: isize) -> (u8, u8){

//     const DIRS: [(isize, isize); 4] = [
//         (1, 0),  // 0: right
//         (0, -1), // 1: up
//         (-1, 0), // 2: left
//         (0, 1),  // 3: down
//     ];

//     let hard_pipes: Vec<u8> = DIRS
//         .iter()
//         .enumerate()
//         .filter_map(|(side, &(dx, dy))| {
//             let val = self.get(x + dx, y + dy)?;
//             let bitshift = (side + 2) % 4;
//             ((((val >> bitshift) & 1) == 1) && val != 15).then_some(1 << side as u8)
//         }).collect();

//     let is_open: Vec<u8> = DIRS
//         .iter()
//         .enumerate()
//         .filter_map(|(side, &(dx, dy))| {
//             let val = self.get(x + dx, y + dy)?;
//             let bitshift = (side + 2) % 4;
//             (((val >> bitshift) & 1) == 1).then_some(1 << side as u8)
//         })
//         .collect();

//     (hard_pipes, is_open)
// }


    pub fn get(&self, x: isize, y: isize) -> Option<u8> {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            Some(self.data[y as usize * self.width + x as usize])
        } else {
            None
        }
    }
    
    pub fn set(&mut self, x: isize, y: isize, val: u8) -> bool {
        if let Some(cell) = self.get_mut(x, y) {
            *cell = val;
            true
        } else {
            false
        }
    }
    pub fn get_mut(&mut self, x: isize, y: isize) -> Option<&mut u8> {
        if x >= 0 && y >= 0 && (x as usize) < self.width && (y as usize) < self.height {
            Some(&mut self.data[y as usize * self.width + x as usize])
        } else {
            None
        }
    }

    pub fn plot(&self) {
        for y in 0..self.height {
            let row: String = (0..self.width)
                .map(|x| {
                    let val = self.data[y * self.width + x];

                    self.mapping.iter().find(|(_, &code)| code == val).map(|(&key, _)| key).unwrap()
                })
                .collect();
            println!("{row}");
        }
        println!();
    }

    fn iter_coords(&self) -> impl Iterator<Item = ((usize, usize), u8)> + '_ {
        self.data.iter().enumerate().map(|(i, &val)| {
            let x = i % self.width;
            let y = i / self.width;
            ((x, y), val)
        })
    }

    fn get_print_time(&self) -> u64{
        let print_times: HashMap<u8, u32> = HashMap::from([
            (0b0000_1010, 2),
            (0b0000_0101, 3),
            (0b0000_1001, 5),
            (0b0000_1100, 7),
            (0b0000_0011, 11),
            (0b0000_0110, 13),
            (0b0000_0000, 0),
            (0b0000_1111, 0),

        ]);
        let mut s:u64 = 0;
        for yy in 0..self.height as u64{
            for xx in 0..self.width as u64 {
                let factor = 1 + xx * 1000 + yy; 
                s += *print_times.get(&self.get(xx as isize, yy as isize).unwrap()).unwrap() as u64 * factor ;
            }
        }
        return s
        // 3659113827 too low

        


    }

}


fn parse_grid(path: &PathBuf) -> Grid {
    let lines = read_lines(path);
    let mut mapping: HashMap<char, u8> = HashMap::new();
    // 0 down, 0 left, 0 up, 0 right, 0 blocked
    mapping.insert('#', 0b0000_0000);
    mapping.insert('L', 0b0000_0011);
    mapping.insert('-', 0b0000_0101);
    mapping.insert('F', 0b0000_1001);
    mapping.insert('J', 0b0000_0110);
    mapping.insert('|', 0b0000_1010);
    mapping.insert('7', 0b0000_1100);
    mapping.insert('.', 0b0000_1111);




    let mut grid =  Grid::new(lines[0].len(), lines.len(), 0);
    grid.mapping = mapping;
    for (jj, line) in lines.iter().enumerate() {
        for (ii, char) in line.chars().enumerate() {
            grid.set(ii as isize, jj as isize, grid.mapping.get(&char).expect("Invalid mapping").to_owned());
        }
    }

    return grid

}

fn find_stationary(grid: &mut Grid) {
    for yy in 0..grid.height as isize {
        for xx in 0..grid.width as isize {
            let val = grid.get(xx, yy).unwrap();
            if val != 15 { continue; }

            let (is_open, hard_pipes) = grid.check_adjacent(xx, yy);
            match hard_pipes.count_ones() {
                2 => { grid.set(xx, yy, hard_pipes); },
                1 => {
                    if is_open.count_ones() == 1 {
                        grid.set(xx, yy, hard_pipes + is_open);
                    }

                },
                0 => {
                    if is_open.count_ones() == 2 {
                        grid.set(xx, yy, is_open);
                    }
                }
                _ => {}

            }
        }
    }
}


fn recursive_search(ind: usize, grid: &mut Grid, answers: &mut Vec<Grid>){


    let y = (ind / grid.width) as isize;
    let x = ind as isize - y * grid.width as isize;

    if let Some(val)= &grid.get(x, y) {
        if *val != 15 {
            recursive_search(ind + 1, grid, answers);
            return;
        }
    } else {
        answers.push(grid.clone());
        return;
    }


    
    let (is_open, hard_pipes) = grid.check_adjacent(x, y);
    // println!("{is_open:b}, {hard_pipes:b}");
    // grid.plot();
    if (is_open.count_ones() + hard_pipes.count_ones()) <= 1 || hard_pipes.count_ones() >= 3 {
        return;
    }
    match hard_pipes.count_ones() {
        0 => {
            for ii in 0..4 {
                if ((is_open >> ii) & 1) == 1 {
                    for jj in 0..4 {
                        if (((is_open >> jj) & 1) == 1) && ii != jj {
                            grid.set(x, y, (1 << ii) + (1 << jj));
                            // println!("{:b}", (1 << ii) + (1 << jj));
                            recursive_search(ind+1, grid, answers);
                            grid.set(x, y,15);
                        }
                    }
                }
                
            }
        },
        1 => {
            for ii in 0..4 {
                if ((hard_pipes >> ii) & 1) == 1 {
                    for jj in 0..4 {
                        if ((is_open >> jj) & 1) == 1 {
                            grid.set(x, y, (1 << ii) + (1 << jj));
                            recursive_search(ind+1, grid, answers);
                            grid.set(x, y,15);
                        }
                    }
                }
            }
        },
        2 => {
            grid.set(x, y, hard_pipes);
            recursive_search(ind+1, grid, answers);
            grid.set(x, y,15);
        }
        _ => {
            panic!("Error in the recursive_search")
        }
    }

}



fn silver(path:&PathBuf){
    let mut grid = parse_grid(path);
    grid.plot();
    let mut answers: Vec<Grid> = Vec::new();

    let mut data = grid.data.clone();
    find_stationary(&mut grid);
    while grid.data != data {
        data = grid.data.clone();
        find_stationary(&mut grid);
    }
    grid.plot();
    let t = grid.get_print_time();
    println!("{t}");
    
    // recursive_search(0, &mut grid, &mut answers);

    // let max_s = 0; 
    // let mut best_grid = grid; 
    // for answer in answers {
    //     let s = answer.get_print_time();
    //     println!("{s}");
    //     answer.plot();
    // }
}

fn gold(path:&PathBuf){
    let lines = read_lines(path);
}

fn main() {

    let use_test = std::env::args().nth(1).as_deref() == Some("test");
    let filename = if use_test { "test.txt" } else { "input.txt" };
    let path  = Path::new(file!()).parent().unwrap().join(filename);
    println!("{:?}", path);
    silver(&path);
    gold(&path);
}
