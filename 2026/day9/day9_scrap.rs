use aoc::{parse_nums, read_lines};
use std::{collections::HashMap, path::{Path, PathBuf}};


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



fn check_adjacent(&self, x: isize, y: isize) -> Vec<(u8, u8)>{
    println!("{:?}", self.get(x, y).unwrap());

    const DIRS: [(isize, isize); 4] = [
        (1, 0),  // 0: right
        (0, -1), // 1: up
        (-1, 0), // 2: left
        (0, 1),  // 3: down
    ];

    let is_open: Vec<(u8, u8)> = DIRS
        .iter()
        .enumerate()
        .filter_map(|(side, &(dx, dy))| {
            let val = self.get(x + dx, y + dy)?;
            let bitshift = (side + 2) % 4;
            (((val >> bitshift) & 1) == 1).then_some((val,1 << side as u8))
        })
        .collect();

    is_open
}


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



fn silver(path:&PathBuf){
    let mut grid = parse_grid(path);
    grid.plot();
    for yy in 0..grid.height as isize {
        for xx in 0..grid.width as isize {
            if let Some(val) = grid.get(xx, yy) {
                if val != 15 {
                    continue;
                }
            }
            let is_open = grid.check_adjacent(xx, yy);
            if is_open.len() == 2 {
                grid.set(xx, yy,is_open[0].1 + is_open[1].1);
            } else if is_open.iter().filter(|(value, _)| *value != 15).count() == 2 {
                let filtered: u8 = is_open.iter().filter(|(value, _)| *value != 15).map((|(value, side)| side)).sum();
                grid.set(xx, yy,filtered);
            }
            println!("{:?}", is_open)
        }
    }
    // println!("{:?}", grid)
    grid.plot();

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
