use langtonutils::{AntBoard, BoardError, Direction};
use langtonutils::{MAX_COLS, MAX_ROWS, MAX_ANTS};
use std::io;
use std::time::Duration;

fn errorhandle(result: Result<(), BoardError>) {
    match result {
        Ok(()) => (),
        Err(e) => {
            eprintln!("{:?}", e);
            std::process::exit(1);
        }
    }
}

fn getnumber(cap: usize) -> usize {
    println!("The maximum value is {}.", cap);
    let mut value = None;
    while value.is_none() {
        let mut buf = String::from("");
        let size = io::stdin().read_line(&mut buf);
        match size {
            Ok(_s) => (),
            Err(e) => {
                eprintln!("{}", e);
                continue;
            }
        }
        buf = buf.trim().to_string();
        let val = buf.parse::<usize>();
        match val {
            Ok(num) => {
                if num <= cap {
                    value = Some(num);
                } else {
                    eprintln!("{}", io::Error::other("This input is too large."))
                }
            }
            Err(_e) => eprintln!(
                "{}",
                io::Error::other("Your input must be a non-negative number.")
            ),
        }
    }
    value.unwrap()
}

fn getpattern(maxlen: usize) -> String {
    println!("The maximum length is {}.", maxlen);
    println!("Accepted characters are: 'R', 'L', and 'F'.");
    let mut output = None;
    'request: while output.is_none() {
        let mut buf = String::from("");
        let size = io::stdin().read_line(&mut buf);
        match size {
            Ok(_s) => (),
            Err(e) => {
                eprintln!("{}", e);
                continue;
            }
        }
        buf = buf.trim().to_string();
        if buf.chars().count() > maxlen {
            eprintln!("{}", io::Error::other("Your pattern is too long."));
        } else if buf.chars().count() == 0 {
            eprintln!(
                "{}",
                io::Error::other("Your pattern must contain a symbol.")
            )
        } else {
            for symbol in buf.chars() {
                if symbol.to_lowercase().to_string() != "f"
                    && symbol.to_lowercase().to_string() != "l"
                    && symbol.to_lowercase().to_string() != "r"
                {
                    eprintln!(
                        "{}",
                        io::Error::other("Your pattern contains an invalid character.")
                    );
                    continue 'request;
                }
            }
            output = Some(buf);
        }
    }
    output.unwrap()
}

fn getdirection() -> Option<Direction> {
    println!("You may choose 'Right', 'Up', 'Down', or 'Left'.");
    println!("(This is not case-sensitive.)");
    println!("(If your input is invalid, it will default to Up.)");
    let mut output = None;

    let mut buf = String::from("");
    let size = io::stdin().read_line(&mut buf);
    match size {
        Ok(_s) => (),
        Err(e) => {
            eprintln!("{} \n Invalid input, defaulting to 'Up'.", e);
        }
    }
    buf = buf.trim().to_lowercase().to_string();
    match buf.as_str() {
        "r" | "right" => output = Some(Direction::Right),
        "u" | "up" => output = Some(Direction::Up),
        "l" | "left" => output = Some(Direction::Left),
        "d" | "down" => output = Some(Direction::Down),
        _ => eprintln!(
            "{}",
            io::Error::other("Unrecognized input, defaulting to 'Up'.")
        ),
    }
    output
}

fn getant(height:usize, width:usize, count:usize, board: &mut AntBoard) -> bool {
    let suffix = match count {
        1 => "st", 
        2 => "nd", 
        3 => "rd", 
        _ => "th"
    };
    println!("Would you like to place a {}{} ant?", count, suffix); 
    println!("If yes, type 'Y' or 'Yes'. Type anything else to decline.");
    let mut buf = String::from("");
    let size = io::stdin().read_line(&mut buf);
    match size {
        Ok(_s) => (),
        Err(e) => {
            eprintln!("{} \n Invalid input, declining the ant.", e);
            return false
        }
    }
    buf = buf.trim().to_lowercase().to_string();
    match buf.as_str() {
        "y" | "yes" => {
            board.print();
            println!("This is the board. On what row would you like to place the ant?");
            println!("(This uses 0-indexing.)");
            let row = getnumber(height - 1);
            println!("And what column would you like the ant to be?");
            let col = getnumber(width - 1);
            println!("Which direction would you like it to face?");
            let dir = getdirection();
            errorhandle(board.add_ant(row, col, dir));
            return true
        },
        _ => { println!("Understood, we won't place an ant."); 
        return false} 
    }
}

fn main() {
    println!("Welcome to the Langton's Ant simulator. How wide would you like the board to be?");
    let width = getnumber(MAX_COLS);
    println!("And how tall would you like the board to be?");
    let height = getnumber(MAX_ROWS);
    println!("What movement pattern would you like?");
    let pattern = getpattern(7);
    let attempt = AntBoard::new(height, width, pattern);
    match attempt {
        Err(error) => eprintln!("{:?}", error),
        Ok(mut board) => {
            for i in 1..=MAX_ANTS {
                if !getant(height, width, i, &mut board) {
                    break
                }
            }
            println!("How many steps of the game do you want?");
            let cycles = getnumber(100_000); 
            println!("Finally, how many milliseconds per game step would you like?");
            println!("(If you put a large number of cycles, I suggest a small number here.)");
            let interval = Duration::from_millis(getnumber(2_000).try_into().unwrap());
            
            errorhandle(board.gameloop(cycles, interval));
        }
    }
}
