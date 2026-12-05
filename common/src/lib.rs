use std::process;

pub fn print_and_exit(msg: &str) -> !{
    eprintln!("{}", msg);
    process::exit(1);
}

/// parses commands line args [part] [file_name]
/// # Returns
/// Result containing (part, file_name) or error message
pub fn parse_args(args : &[String]) -> Result<(&str, &str), String>{
    if args.len() < 3{
        return Err(String::from("Too Few Args Provided\nUsage: cargo run --release -p day01 part[1|2] file.txt"));
    }
    let part = &args[1];
    let file_name = &args[2];
    Ok((part, file_name))
}

