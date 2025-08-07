use std::env;

fn main() {
    // env::args() gives us an iterator. .collect() turns it into a collection, like a Vector.
    let args: Vec<String> = env::args().collect();

    // dbg! is a handy macro for printing variables and where they are in the code.
    let query = &args[1];
    let file_path = &args[2];

    println!("In file '{}'", file_path);

    let contents = std::fs::read_to_string(file_path)
        .expect("Something went wrong reading the file");

    for line in contents.lines() {
    // Check if the line contains our query string
    if line.contains(query) {
        // If it does, print the line
        println!("{}", line);
        }
    }

}