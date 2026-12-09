use std::env;

mod solution_1;
mod solution_2;

fn main() {
    let args: Vec<String> = env::args().collect();

    match args[1].as_str() {
        "1" => solution_1::solution(),
        "2" => solution_2::solution(),
        _ => ()
    }
}