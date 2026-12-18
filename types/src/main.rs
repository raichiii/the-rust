use std::fs::File;
use std::io::Read;

fn main() {
    let mut greeting_file = File::open("hello.txt").unwrap_or_else(|error| {
        panic!("Problem opening the file: {:?}", error);
    });

    let mut contents = String::new();
    greeting_file
    .read_to_string(&mut contents)
    .expect("");

    println!("{:?}", contents);

    contents = contents.trim().to_string();

    println!("{:?}", contents)
}