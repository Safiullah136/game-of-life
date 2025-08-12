const NUM_ROWS : usize = 10;
const NUM_COLS : usize = 10;
const MAX_Gen : usize = 10;

pub struct Grid {
    num_rows: usize,
    num_cols: usize,
    elems: Vec<usize>,
}

impl Grid {
    pub fn new(num_rows: usize, num_cols: usize) -> Grid {
        Grid {
            num_rows: num_rows,
            num_cols: num_cols,
            elems: vec![0; num_rows * num_cols],
        }
    }

    pub fn size(&self) -> (usize, usize) {
        (self.num_rows, self.num_cols)
    }

    pub fn get(&self, row: usize, col: usize) -> Option<usize> {
        if row < self.num_rows && col < self.num_cols {
            Some(self.elems[row * self.num_cols + col])
        } else {
            None
        }
    }

    pub fn set(&mut self, row: usize, col: usize, val: usize) -> Result<(), &'static str> {
        if row < self.num_rows && col < self.num_cols {
            self.elems[row * self.num_cols + col] = val;
            Ok(())
        }
        else {
            Err("You tried to access the grid out of bound!")
        }
    }

    pub fn display(&self) {
        for row in 0..self.num_rows {
            let mut line = String::new();
            for col in 0..self.num_cols {
                if self.get(row, col).unwrap() == 1 {
                    line.push('#');
                }
            }
            println!("{}", line);
        }
    }

    pub fn clear(&mut self) {
        for i in self.elems.iter_mut() {
            *i = 0;
        }
    }
}

pub fn compute_next_gen(grid: &mut Grid) {
    for i in 0..grid.num_rows {
        for j in 0..grid.num_cols {
            let mut sum : usize = 0;
            let mut min_i : bool = false;
            let mut min_j : bool = false; 
            let mut max_i : bool = false;
            let mut max_j : bool = false; 

            if i > 0 {
                sum += grid.get(i - 1, j).unwrap();
                min_i = true;
            }
            if j > 0 {
                sum += grid.get(i, j - 1).unwrap();
                min_j = true;
            }
            if i < grid.num_rows - 1 {
                sum += grid.get(i + 1, j).unwrap();
                max_i = true;
            }
            if j < grid.num_cols - 1 {
                sum += grid.get(i, j + 1).unwrap();
                max_j = true;
            }

            if min_i && min_j {
                sum += grid.get(i - 1, j - 1).unwrap();
            }
            if min_i && max_j {
                sum += grid.get(i - 1, j + 1).unwrap();
            }
            if max_i && min_j {
                sum += grid.get(i + 1, j - 1).unwrap();
            }
            if max_i && max_j {
                sum += grid.get(i + 1, j + 1).unwrap();
            }

            if grid.get(i, j).unwrap() == 1 && sum != 3 && sum != 2 {
                grid.set(i, j, 0);
            } else if grid.get(i, j).unwrap() == 0 && sum == 3 {
                grid.set(i, j, 1);
            }
        }
    }
}

fn main() {
    let mut grid : Grid = Grid::new(NUM_ROWS, NUM_COLS);
    // println!("Enter the row and col of cell that are alive initially(at individual lines): ");

    for i in 0..NUM_ROWS {
        for j in 0..NUM_COLS {
            if ((i + j) % 2 == 1) {
                grid.set(i, j, 1);
            }
        }
    }

    for i in 0..MAX_Gen {
        println!("\n{} Gen", i + 1);
        grid.display();
        compute_next_gen(&mut grid);
    }
}
