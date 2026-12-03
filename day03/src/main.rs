use std::env;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let args : Vec<String> = env::args().collect(); 
    let (part, file_name) = match common::parse_args(&args){
        Ok(tup) => tup,
        Err(msg) => common::print_and_exit(&msg),
    };
    let grid = match process_file(file_name){
        Ok(grid) => grid,
        Err(msg) => common::print_and_exit(&msg),
    };
    let squares = if part == "part1" {
        find_squares(&grid)
    } else if part == "part2" {
        find_rotated_squares(&grid)
    } else {
        common::print_and_exit("Invalid Part passed\nUsage: cargo run --release -p day01 part[1|2] file.txt")
    };
    println!("Found {} squares", squares);
}


fn process_file(file_name : &str) -> Result<Vec<Vec<char>>, String>{
    let mut grid = vec![];
    let file = match File::open(file_name){
        Ok(file) => file,
        Err(e) => return Err(format!("Error reading file {}: {}", file_name, e))
    };
    let reader = BufReader::new(file);
    for (line_number, line) in reader.lines().enumerate(){
        let line = match line{
            Ok(line) => line,
            Err(e) => return Err(format!("Error reading {} on line {}: {}", file_name, line_number, e)),
        };
        if line.trim().is_empty(){
            continue;
        }
        grid.push(vec![]);
        for char in line.chars(){
            grid[line_number].push(char);
        }
    }
    Ok(grid)
}

fn is_square(grid : &[Vec<char>], (x1, y1) : (usize, usize), (x2, y2) : (usize, usize)) -> bool{
    grid[x1][y1] == '#' && grid[x1][y1] == grid[x2][y2] && grid[x1][y1] == grid[x1][y2] && grid[x1][y1] == grid[x2][y1]
}

fn find_squares(grid : &[Vec<char>]) -> usize{
    let mut squares = 0;
    for i in 0..grid.len(){
        for j in 0..grid[0].len(){
            let mut k = 1;
            while i + k < grid.len() && j + k < grid[0].len(){
                if is_square(grid, (i, j), (i+k, j+k)){
                    squares += 1;
                }
                k += 1;
            }
        }
    }
    squares
} 

fn is_rotated_square(grid : &[Vec<char>], (row, col) : (usize, usize), (down, right) : (usize, usize)) -> bool{
    if row + down < grid.len() && row + right < grid.len() && row + down + right < grid.len() && col + right < grid.len() && col >= down && col + right >= down{
        return grid[row][col] == '#' && grid[row][col] == grid[row + down][col + right] && grid[row][col] == grid[row + right][col - down] && grid[row][col] == grid[row + down + right][col - down + right];
    }
    false
}

fn find_rotated_squares(grid : &[Vec<char>]) -> usize{
    let mut squares = 0;
    for i in 0..grid.len(){
        for j in 0..grid[0].len(){
            for right in 1..(grid[0].len() - j){
                for down in 0..(grid.len() - i){
                    if is_rotated_square(grid, (i, j), (down, right)){
                        squares += 1;
                    }
                }
            }
        }
    }
    squares
}
