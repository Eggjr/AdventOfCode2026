use std::fs;
use std::env;

#[derive(PartialEq, Eq, PartialOrd, Ord)]
enum Move{
    R,
    V,
    B,
    G,
    Y,
    O,
}

impl TryFrom<char> for Move{
    type Error = String;
    fn try_from(move_char : char) -> Result<Self, Self::Error>{
        match move_char{
           'r' => Ok(Move::R),
           'o' => Ok(Move::O),
           'y' => Ok(Move::Y),
           'g' => Ok(Move::G),
           'b' => Ok(Move::B),
           'v' => Ok(Move::V),
           _ => Err(format!("Could not read char '{}' to Move\nMust be [r|o|y|g|b|v]", move_char))
        }
    }
}

impl From<&Move> for usize{
    fn from(mv: &Move) -> usize{
        match mv{
            Move::R => 1,
            Move::O => 2,
            Move::Y => 3,
            Move::G => 4,
            Move::B => 5,
            Move::V => 6,
        }
    }
}

fn main() {
    let args : Vec<String> = env::args().collect();
    let (part, file_name) = match common::parse_args(&args){
        Ok(tup) => tup,
        Err(msg) => common::print_and_exit(&msg),
    };
    let mut moves = match process_file(file_name){
        Ok(moves) => moves,
        Err(msg) => common::print_and_exit(&msg),
    };
    let distance = if part == "part1"{
       calculate_distance(&moves)
    } else if part == "part2" {
        moves.sort();
        calculate_distance(&moves)
    } else {
        common::print_and_exit("Invalid Part passed\nUsage: cargo run --release -p day01 part[1|2] file.txt");
    };
    println!("The distance is {}", distance);
}

fn process_file(file_name : &str) -> Result<Vec<Move>, String>{
    let mut moves = vec![];
    let text = match fs::read_to_string(file_name){
        Ok(text) => text,
        Err(e) => return Err(format!("Error reading {}: {}", file_name, e))
    };
    for move_char in text.chars(){
        if move_char == '\n' {
            continue;
        }
        let mv = Move::try_from(move_char)?;
        moves.push(mv);
    }
    Ok(moves)
}

fn transition(start : &Move, mv: &Move) -> usize{
    let start_val : usize = start.into();
    let end_val : usize = mv.into();
    if start_val < end_val{
        end_val - start_val
    } else {
        end_val - start_val + 6
    }
}

fn calculate_distance(moves : &[Move]) -> usize{
    let mut distance : usize = 0; 
    let mut prev_move = &Move::R;
    for mv in moves{
        distance += transition(prev_move, mv);
        prev_move = mv;
    }
    distance
}
