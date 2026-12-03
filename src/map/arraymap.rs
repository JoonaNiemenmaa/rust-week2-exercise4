pub struct Map {
    width: u32,
    height: u32,

    x: u32,
    y: u32,
}

pub enum Direction {
    Up,
    Right,
    Down,
    Left,
}

pub fn create_map() -> [[char; 5]; 5] {
    let mut map = [['*'; 5]; 5];
    map[2][2] = 'x';
    map
}

pub fn create_map_ehe() -> Map {
    Map {
        width: 5,
        height: 5,

        x: 2,
        y: 2,
    }
}

impl Map {
    pub fn move_x(&mut self, dir: Direction) {
        match dir {
            Direction::Down => {
                if self.y < self.height - 1 {
                    self.y += 1
                } else {
                    println!("Can't move out of the map")
                }
            }
            Direction::Up => {
                if self.y > 0 {
                    self.y -= 1
                } else {
                    println!("Can't move out of the map")
                }
            }
            Direction::Right => {
                if self.x < self.width - 1 {
                    self.x += 1
                } else {
                    println!("Can't move out of the map")
                }
            }
            Direction::Left => {
                if self.x > 0 {
                    self.x -= 1
                } else {
                    println!("Can't move out of the map")
                }
            }
        };
    }

    pub fn print_map(&self) {
        for y in 0..self.height {
            for x in 0..self.width {
                if self.x == x && self.y == y {
                    print!("x");
                } else {
                    print!("*");
                }
                if x < self.width - 1 {
                    print!(" ")
                }
            }
            println!("");
        }
    }
}
