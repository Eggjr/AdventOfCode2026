use std::fs::File;
use std::io::{BufRead, BufReader};
use std::env;

fn main() {
    let args : Vec<String> = env::args().collect(); 
    let (part, file_name) = match common::parse_args(&args){
        Ok(tup) => tup,
        Err(msg) => common::print_and_exit(&msg),
    };
    let barcodes = match process_file(file_name){
        Ok(barcodes) => barcodes,
        Err(msg) => common::print_and_exit(&msg),
    };
    let num_instructions = if part == "part1" {
        count_instructions(&barcodes)
    }
    else if part == "part2"{
        let barcode = vec![barcodes.concat()];
        count_instructions(&barcode)
    } 
    else {
        common::print_and_exit("Invalid Part passed\nUsage: cargo run --release -p day01 part[1|2] file.txt")
    };
    println!("Total instructions used: {}", num_instructions);
}


fn process_file(file_name : &str) -> Result<Vec<String>, String>{
    let mut barcodes : Vec<String> = vec![];
    let file = match File::open(file_name){
        Ok(file) => file,
        Err(e) => return Err(format!("Error reading {}: {}", file_name, e)),
    };
    let reader = BufReader::new(file);
    for (line_number, line) in reader.lines().enumerate(){
        let line = match line{
            Ok(line) => line,
            Err(e) => return Err(format!("Error reading {} on line {}: {}", file_name, line_number, e)),
        };
        barcodes.push(line);
    }
    Ok(barcodes)
}

fn check_pattern(mut instruction : Vec<char>, barcode : &str) -> Option<usize>{
    let instruction_length = instruction.len();
    for (i, c) in barcode.chars().enumerate(){
        let index = i % instruction_length;
        if instruction[index] == '?' && c != '?'{
            instruction[index] = c;
        }
        else if instruction[index] != c && c != '?'{
            return None
        }
    }
    Some(instruction_length)
}

fn count_instructions(barcodes : &[String]) -> usize{
    let mut num_instructions = 0;
    for barcode in barcodes{
        let mut substr = vec![];
        for c in barcode.chars(){
            substr.push(c);
            if let Some(count) =  check_pattern(substr.clone(), barcode){
                //println!("Pattern: {:?}, count: {}", substr, count);
                num_instructions += count;
                break;
            };
        }
    }
    num_instructions
}
