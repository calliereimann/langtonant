use langtonutils::{AntBoard, BoardError, Direction};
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

fn main() {
    let interval = Duration::from_millis(250);
    let attempt = AntBoard::new(7, 7, String::from("lr"));
    match attempt {
        Err(error) => eprintln!("{:?}", error),
        Ok(mut board) => {
            errorhandle(board.add_ant(3, 3, Some(Direction::Right)));
            errorhandle(board.gameloop(100, interval));
        }
    }
}
