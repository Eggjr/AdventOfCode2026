use std::fs;
use std::env;
use std::collections::{BTreeMap, HashSet, HashMap};

#[derive(Debug, Copy, Clone)]
enum Instruction{
    Append(usize),
    Times(usize),
    Divide(usize),
    Replace(usize, usize),
    Oct,
    Bksp,
}

impl core::str::FromStr for Instruction{
    type Err = String;

    fn from_str(instruction_string : &str) -> Result<Instruction, Self::Err>{
        let trimmed = match instruction_string.strip_prefix('[').and_then(|s| s.strip_suffix(']')){
            Some(trimmed) => trimmed,
            None => return Err(format!("Error processing instruction: {}", instruction_string)),
        };
        match trimmed{
            "bksp" => Ok(Instruction::Bksp),
            "oct" => Ok(Instruction::Oct),
            numeric => {
                if numeric.starts_with('*'){
                    let numeric = match numeric.strip_prefix('*'){
                        Some(number) => number,
                        None => return Err(format!("Invalid Multiply Instruction: {}", instruction_string)),
                    };
                    let value = match numeric.parse::<usize>(){
                        Ok(value) => value,
                        Err(e) => return Err(format!("Error reading instruction {}: {}", instruction_string, e)),
                    };
                    Ok(Instruction::Times(value))
                }
                else if numeric.starts_with('/'){
                    let numeric = match numeric.strip_prefix('/'){
                        Some(number) => number,
                        None => return Err(format!("Invalid Division Instruction: {}", instruction_string)),
                    };
                    let value = match numeric.parse::<usize>(){
                        Ok(value) => value,
                        Err(e) => return Err(format!("Error reading instruction {}: {}", instruction_string, e)),
                    };
                    Ok(Instruction::Divide(value))

                }       
                else if numeric.contains("->"){
                    if let Some((value1, value2)) = numeric.split_once("->"){
                        let value1 = match value1.parse::<usize>(){
                            Ok(value1) => value1,
                            Err(e) => return Err(format!("Error reading instruction {}: {}", instruction_string, e)),
                        };
                        let value2 = match value2.parse::<usize>(){
                            Ok(value2) => value2,
                            Err(e) => return Err(format!("Error reading instruction {}: {}", instruction_string, e)),
                        };
                        return Ok(Instruction::Replace(value1, value2));
                    }
                    Err(format!("Invalid replace instruction: {}", instruction_string))

                }
                else{
                    match numeric.parse(){
                            Ok(value) => Ok(Instruction::Append(value)),
                            Err(e) => Err(format!("Error reading instruction {}: {}", instruction_string, e)),
                    }
                }
            }
        }
        
    }
}

fn main() {
    let args : Vec<String> = env::args().collect();
    let (part, file_name) = match common::parse_args(&args){
        Ok(tup) => tup,
        Err(msg) => common::print_and_exit(&msg),
    };
    let instructions = match process_file(file_name){
        Ok(instructions) => instructions,
        Err(msg) => common::print_and_exit(&msg),
    };
    let sum = if part == "part1" {
        find_and_sum_distinct_values(&instructions)
    }
    else if part == "part2" {
        find_and_sum_all_distinct_values(&instructions)
    }
    else if part == "part1debug"{
        debug_find_and_sum_distinct_values(&instructions)
    }
    else {
        common::print_and_exit("Invalid Part passed\nUsage: cargo run --release -p day01 part[1|2] file.txt")
    };
    println!("The sum is: {}", sum);
}


fn process_file(file_name : &str) -> Result<Vec<Instruction>, String>{
    let text = match fs::read_to_string(file_name){
        Ok(text) => text,
        Err(e) => return Err(format!("Error reading {}: {}", file_name, e)),
    };
    let instruction_strings : Vec<&str> = text.split(' ').collect();
    let mut instructions = vec![];
    for instruction_string in instruction_strings{
        let instruction_string = instruction_string.trim();
        let instruction = instruction_string.parse::<Instruction>()?;
        instructions.push(instruction)
    }
    Ok(instructions)
}

fn apply_instruction(instruction : &Instruction, mut value : usize) -> usize{
    match instruction{
        Instruction::Append(val) => value * 10 + val,
        Instruction::Times(val) => value * val,
        Instruction::Divide(val) => value / val,
        Instruction::Replace(from, to) => {
            if value == 0 && *from == 0{
                return *to;
            }
            let mut replaced = 0;
            let mut place = 1;
            while value > 0{
                if value % 10 == *from{
                    replaced += to * place;
                }
                else{
                    replaced += (value % 10) * place;
                }
                value /= 10;
                place *= 10;
            }
            replaced
        },
        Instruction::Oct => {
            let mut new_value = 0;
            let mut place = 1;
            while value > 0{
                let remainder = value % 8;
                value /= 8;
                new_value += remainder * place;
                place *= 10;
            }
            new_value
        },
        Instruction::Bksp => 
            value / 10,
    }
}

fn find_and_sum_distinct_values(instructions: &[Instruction]) -> usize{
    let mut distinct_values : HashSet<usize> = HashSet::new();
    distinct_values.insert(0);
    for instruction1 in instructions{
        let value1 = apply_instruction(instruction1, 0);
        distinct_values.insert(value1);
        for instruction2 in instructions{
            let value2 = apply_instruction(instruction2, value1);
            distinct_values.insert(value2);
            for instruction3 in instructions{
                let value3 = apply_instruction(instruction3, value2);
                distinct_values.insert(value3);
            }
        }
    }
    distinct_values.iter().sum()
}

fn debug_find_and_sum_distinct_values(instructions: &[Instruction]) -> usize{
    let mut distinct_values : HashMap<usize, Vec<Instruction>> = HashMap::new();
    let i = Instruction::Append(0);
    let default = vec![i];
    distinct_values.insert(0, default);
    for instruction1 in instructions{
        let mut current_instructions : Vec<Instruction> = vec![];
        current_instructions.push(*instruction1);
        let v1 = apply_instruction(instruction1, 0);
        if let Some(v) = distinct_values.get(&v1) && v.len() > current_instructions.len(){
            distinct_values.insert(v1, current_instructions.clone());
        }
        distinct_values.entry(v1).or_insert_with(|| current_instructions.clone());
        for instruction2 in instructions{
            current_instructions.push(*instruction2);
            let v2 = apply_instruction(instruction2, v1);
            if let Some(v) = distinct_values.get(&v2) && v.len() > current_instructions.len(){
                distinct_values.insert(v2, current_instructions.clone());
            }
            distinct_values.entry(v2).or_insert_with(|| current_instructions.clone());
            for instruction3 in instructions{
                current_instructions.push(*instruction3);
                let v3 = apply_instruction(instruction3, v2);
                distinct_values.entry(v3).or_insert_with(|| current_instructions.clone());
                current_instructions.pop();
            }
            current_instructions.pop();
        }
        current_instructions.pop();
    }
    let sorted : BTreeMap<_, _> = distinct_values.into_iter().collect();
    for (key, val) in sorted.iter(){
        println!("{}: {:?}",key, val);
    }
    sorted.keys().sum()
}

fn apply_instruction_bounded(instruction : &Instruction, mut value : usize) -> Option<usize>{
    let potential_val = match instruction{
        Instruction::Append(val) => value * 10 + val,
        Instruction::Times(val) => value * val,
        Instruction::Divide(val) => value / val,
        Instruction::Replace(from, to) => {
            let mut replaced = 0;
            if value == 0 && *from == 0{
                replaced = *to;
            }
            else{
                let mut place = 1;
                while value > 0{
                    if value % 10 == *from{
                        replaced += to * place;
                    }
                    else{
                        replaced += (value % 10) * place;
                    }
                    value /= 10;
                    place *= 10;
                }
            }
            replaced
        },
        Instruction::Oct => {
            let mut new_value = 0;
            let mut place = 1;
            while value > 0{
                let remainder = value % 8;
                value /= 8;
                new_value += remainder * place;
                place *= 10;
            }
            new_value
        },
        Instruction::Bksp => 
            value / 10,
    };
    if potential_val > 9999{
        return None;
    }
    Some(potential_val)
}


fn find_and_sum_all_distinct_values(instructions: &[Instruction]) -> usize{
    let mut distinct_values : HashSet<usize> = HashSet::new();
    let mut prev_size = -1;
    distinct_values.insert(0);
    while prev_size < (distinct_values.len() as i64){
        prev_size = distinct_values.len() as i64;
        let mut to_insert = vec![];
        for value in distinct_values.iter(){
            for instruction in instructions{
                if let Some(new_val) = apply_instruction_bounded(instruction, *value){
                    to_insert.push(new_val);
                }
            }
        }
        for val in to_insert{
            distinct_values.insert(val);
        }
    }
    distinct_values.iter().sum()
}
