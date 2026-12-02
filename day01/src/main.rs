use std::io::{BufReader, BufRead};
use std::fs::File;
use std::env;
use std::process;
use std::collections::{HashMap, BinaryHeap};
use std::cmp::Reverse;

fn main() {
    let args : Vec<String> = env::args().collect(); 
    let (part, file_name) = match parse_args(&args){
        Ok(tup) => tup,
        Err(msg) => {
            eprintln!("{}", msg);
            process::exit(1);
        }
    };
    let ids = match process_file(file_name){
        Ok(ids) => ids,
        Err(msg) => print_and_exit(&msg),
    };
    let product;
    if part == "part1"{
        product = product_of_most_common_n(&ids, 3);
    }
    else if part == "part2"{
        product = product_of_least_common_n(&ids, 3);
    }
    else{
        print_and_exit("Invalid Part passed\nUsage: cargo run --release -p day01 part[1|2] file.txt");
    }
        
    println!("The product was {}", product);
}

fn print_and_exit(msg: &str) -> !{
    eprintln!("{}", msg);
    process::exit(1);
}

fn parse_args(args : &[String]) -> Result<(&str, &str), String>{
    if args.len() < 3{
        return Err(String::from("Too Few Args Provided\nUsage: cargo run --release -p day01 part[1|2] file.txt"));
    }
    let part = &args[1];
    let file_name = &args[2];
    Ok((part, file_name))
}

fn process_file(file_name : &str) -> Result<Vec<usize>, String>{
    let mut id_strs : Vec<String> = vec![];
    let file = match File::open(file_name){
        Ok(file) => file,
        Err(e) => return Err(format!("Error Opening {}: {}", file_name, e)),
    };
    let reader = BufReader::new(file);
    for (line_number, line) in reader.lines().enumerate(){
        let line = match line{
            Ok(line) => line,
            Err(e) => return Err(format!("Failure reading {} on line {}: {}", file_name, line_number, e)),
            
        };
        id_strs.push(line);
    }
    let mut ids :Vec<usize> = vec![];
    for (line_number, id_str) in id_strs.iter().enumerate(){
        let id = match id_str.parse::<usize>(){
            Ok(id) => id,
            Err(e) => return Err(format!("Failure converting to integer on line {}: {}", line_number, e)),
        };
        ids.push(id);
    }
    Ok(ids)
}

fn product_of_most_common_n(ids : &[usize], n : usize) -> usize{
    let mut frequency_map : HashMap<usize, usize> = HashMap::new();
    for id in ids{
        let frequency = frequency_map.entry(*id).or_insert(0);
        *frequency += 1;
    }
    let mut heap = BinaryHeap::new();
    for (id, frequency) in frequency_map.iter(){
        heap.push(Reverse((*frequency, *id)));
        if heap.len() > n{
            heap.pop();
        }
    }
    heap.into_iter()
        .map(|x| x.0)
        .fold(1, |acc, x| acc * x.1)
}

fn product_of_least_common_n(ids : &[usize], n : usize) -> usize{
    let mut frequency_map : HashMap<usize, usize> = HashMap::new();
    for id in ids{
        let frequency = frequency_map.entry(*id).or_insert(0);
        *frequency += 1;
    }
    let mut heap = BinaryHeap::new();
    for (id, frequency) in frequency_map.iter(){
        heap.push((*frequency, *id));
        if heap.len() > n{
            heap.pop();
        }
    }
    heap.into_iter()
        .fold(1, |acc, x| acc * x.1)
}
