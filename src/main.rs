use std::io::{self, Read};

mod map;

use map::arraymap::create_map_ehe;

use crate::map::arraymap::Direction;

fn main() {
    let mut map = create_map_ehe();

    loop {
        map.print_map();
        println!("| w) Move up | a) Move left | s) Move down | d) Move right | e) End program |");
        let mut buf = String::new();
        io::stdin()
            .read_line(&mut buf)
            .expect("Error reading stdin.");
        match buf.trim() {
            "e" => break,
            "w" => map.move_x(Direction::Up),
            "a" => map.move_x(Direction::Left),
            "s" => map.move_x(Direction::Down),
            "d" => map.move_x(Direction::Right),
            _ => println!("Unknown choice."),
        }
    }
    println!("Ending the program.");
}
