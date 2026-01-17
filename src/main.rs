use std::io;
mod lz78;

fn main() {
    let mut inpuit = String::new();
    io::stdin()
        .read_line(&mut inpuit)
        .expect("Failed to read line");
    let output = lz78::lz78_encode(inpuit.trim());
    for i in output.iter() {
        print!("({}, {}) ", i.0, i.1);
    }
    let decodeed = lz78::lz78_decode(&output);
    println!("\n{}", decodeed);
}
