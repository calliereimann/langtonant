//! Langton Ant Simulator
//! Callie Reimann 2026

use std::thread::sleep;
use std::time::Duration;

pub const MAX_ROWS: usize = 40;
pub const MAX_COLS: usize = 40;
pub const MAX_ANTS: usize = 3;
const MAX_COLOR: usize = 7;

#[derive(Debug, Clone, Copy)]
pub enum Direction {
    Up,
    Left,
    Down,
    Right,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AntError {
    /// An instruction has managed to get sent to this ant
    /// which isn't "r", "l", or "f".
    /// This is genuinely impossible, but we need it as a
    /// just-in-case for the Match statement.
    InvalidMove { instruction: char },
}

/// Basic Ant type. Each ant keeps track of only its own position and facing.
/// All the rules of the simulation are kept in the board.
#[derive(Debug, Clone, Copy)]
pub struct Ant {
    row: usize,
    col: usize,
    direction: Direction,
}

impl Ant {
    /// This function queries the ant and returns its parameters
    /// It always works, because these parameters always have values.
    /// This does not panic, and does not return errors.
    pub fn location(&self) -> (usize, usize, Direction) {
        (self.row, self.col, self.direction)
    }

    fn turnclock(&mut self) {
        match self.direction {
            Direction::Up => self.direction = Direction::Right,
            Direction::Right => self.direction = Direction::Down,
            Direction::Down => self.direction = Direction::Left,
            Direction::Left => self.direction = Direction::Up,
        }
    }

    fn turncounter(&mut self) {
        match self.direction {
            Direction::Up => self.direction = Direction::Left,
            Direction::Right => self.direction = Direction::Up,
            Direction::Down => self.direction = Direction::Right,
            Direction::Left => self.direction = Direction::Down,
        }
    }

    /// This function takes a character as input and uses it
    /// to tell the ant whether to turn clockwise or counterclockwise.
    /// It also accepts the character 'f' for 'forward', which
    /// makes it not rotate at all.
    /// # Errors:
    /// If a character other than "r, l, f" is submitted, this
    /// will return an AntError::InvalidMove.
    /// This will never panic.
    pub fn rotate(&mut self, rule: char) -> Result<(), AntError> {
        match rule {
            'r' => self.turnclock(),
            'l' => self.turncounter(),
            'f' => return Ok(()),
            _ => return Err(AntError::InvalidMove { instruction: rule }),
        }
        Ok(())
    }
}

///This errortype is based on the ChompError from the chomp assignment.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BoardError {
    /// Board dimensions are zero or exceed the supported limits.
    InvalidSize {
        /// The requested number of rows.
        rows: usize,
        /// The requested number of columns.
        cols: usize,
    },
    /// An ant is being placed outside of the board,
    /// Or the color of a tile outside the board has been requested.
    OutOfBounds {
        /// The requested row, starting from zero.
        row: usize,
        /// The requested column, starting from zero.
        col: usize,
    },
    /// The pattern is either too long or too short.
    InvalidPattern {
        /// The requested pattern
        patternlength: usize,
    },
    /// A color has been requested that is either larger than MAX_COLOR
    /// or is just too large for the board's current colorlist.
    ColorBounds { color: usize },
    /// An instruction has been used that isn't R, L, or F.
    InvalidInstruction { instruction: char },
}

impl From<AntError> for BoardError {
    fn from(item: AntError) -> Self {
        match item {
            AntError::InvalidMove { instruction: c } => {
                BoardError::InvalidInstruction { instruction: c }
            }
        }
    }
}

/// Attribution: While I did change this significantly,
/// The basic structure is taken from ChompError by Bart Massey
impl std::fmt::Display for BoardError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidSize { rows, cols } => {
                write!(f, "invalid board size: {rows} rows, {cols} columns")
            }
            Self::OutOfBounds { row, col } => {
                write!(
                    f,
                    "attempted to view tile at position ({row}, {col}): this is outside the confines of the board."
                )
            }
            Self::InvalidPattern { patternlength } => {
                write!(
                    f,
                    "invalid pattern length: {patternlength}: the pattern must be between 1 and {MAX_COLOR} symbols long."
                )
            }
            Self::ColorBounds { color } => {
                write!(
                    f,
                    "an error has occurred: attempted to access color index {color} despite being invalid."
                )
            }
            Self::InvalidInstruction { instruction } => {
                write!(
                    f,
                    "the character '{instruction}' was given as an instruction. this is not a valid option."
                )
            }
        }
    }
}

/// An Ant Board.
/// This is used to run the Langton's Ant simulation.
/// Note: This board's behavior when multiple ants are present
/// is dependent on the order in which those ants were added to the board.
/// The ant added first will follow the rule of the tile as it currently exists
/// Then the ant added second will follow the rule of the next color in the sequence
/// This continues for any further ants. This can lead to situations where the same
/// starting state leads to different patterns, if the ants were placed in a different
/// order. I consider this to be an intentional part of the code's design.
#[derive(Debug, Clone)]
pub struct AntBoard {
    rows: usize,
    cols: usize,
    board: [[usize; MAX_ROWS]; MAX_COLS],
    pub colors: usize,
    pattern: String,
    ants: [Option<Ant>; MAX_ANTS],
}

impl AntBoard {
    /// Make a new Ant Board, with the given size and pattern.
    /// All squares start as white, and will change according to the
    /// length of the pattern as the ant moves.
    ///
    /// # Errors
    /// Returns BoardError::InvalidSize if the rows or cols exceed 1..MAX_ROWS
    /// and 1..MAX_COLS respectively. Currently, those constants are each equal to 20.
    /// Returns BoardError::InvalidPattern if the pattern is too long, or empty.
    /// The current maximum pattern length is 7. NOTE: This function will allow you
    /// to input invalid patterns! The part of the code that produces an error
    /// for invalid patterns is inside of Ant::Rotate.
    /// However, it should be the case that the getpattern command
    /// in main.rs  successfully filters out all invalid patterns anyway.  
    pub fn new(rows: usize, cols: usize, pattern: String) -> Result<Self, BoardError> {
        let colors = pattern.chars().count();
        if rows > MAX_ROWS || cols > MAX_COLS || rows == 0 || cols == 0 {
            return Err(BoardError::InvalidSize { rows, cols });
        }
        if colors > MAX_COLOR || colors == 0 {
            return Err(BoardError::InvalidPattern {
                patternlength: colors,
            });
        }
        let board = [[0; MAX_ROWS]; MAX_COLS];
        let ants: [Option<Ant>; MAX_ANTS] = [None; MAX_ANTS];
        Ok(AntBoard {
            rows,
            cols,
            board,
            colors,
            pattern: pattern.to_lowercase(),
            ants,
        })
    }

    /// This moves the chosen tile one step forward in the color cycle.
    /// If it reaches the end, it loops back to white.
    /// The order is always fixed:
    /// White -> Black -> Red -> Yellow -> Green -> Blue -> Purple
    fn tile_cycle(&mut self, row: usize, col: usize) -> Result<(), BoardError> {
        if row >= self.rows || col >= self.cols {
            return Err(BoardError::OutOfBounds { row, col });
        }
        self.board[col][row] = (self.board[col][row] + 1) % self.colors;
        Ok(())
    }
    /// This adds an ant to the board at the desired location.
    /// If the location is invalid, the board will respond with an error.
    /// Note: Ants are allowed to occupy the same square. This doesn't cause any
    /// problems, because the ants take turns making their moves. No race conditions
    /// will occur.
    pub fn add_ant(
        &mut self,
        row: usize,
        col: usize,
        dir: Option<Direction>,
    ) -> Result<(), BoardError> {
        let direction = match dir {
            None => Direction::Up,
            Some(d) => d,
        };
        if row >= self.rows || col >= self.cols {
            return Err(BoardError::OutOfBounds { row, col });
        }
        for antindex in 0..self.ants.len() {
            //calming down the borrowchecker
            let ant = &mut self.ants[antindex];
            if ant.is_none() {
                *ant = Some(Ant {
                    row,
                    col,
                    direction,
                });
                break;
            }
        }
        self.print();
        Ok(())
    }

    fn get_color(&self, row: usize, col: usize) -> Result<usize, BoardError> {
        if row >= self.rows || col >= self.cols {
            return Err(BoardError::OutOfBounds { row, col });
        }
        Ok(self.board[col][row])
    }

    fn get_rule(&self, color: usize) -> Result<char, BoardError> {
        match self.pattern.chars().nth(color) {
            Some(a) => Ok(a),
            None => Err(BoardError::ColorBounds { color }),
        }
    }

    ///The steps that the ant follows are:
    /// Move to a new square.
    /// Change direction according to the new square's current color.
    /// Cycle the square's color by one phase.
    /// # Errors:
    /// This function can return an error since it calls other functions that can error.
    /// It does not cause any errors on its own, but it passes errors through itself
    /// using the ? operator. NOTE: The 'self.get_rule' error is a BoardError already,
    /// but the 'ant.rotate' error is an AntError that gets translated to a BoardError.
    fn ant_move(&mut self, ant: &mut Ant) -> Result<(), BoardError> {
        match ant.direction {
            Direction::Right => ant.col = (ant.col + 1) % self.cols,
            Direction::Up => ant.row = (ant.row + (self.rows - 1)) % self.rows,
            Direction::Left => ant.col = (ant.col + (self.cols - 1)) % self.cols,
            Direction::Down => ant.row = (ant.row + 1) % self.rows,
        }
        let rule = self.get_rule(self.get_color(ant.row, ant.col)?)?;
        ant.rotate(rule)?;
        self.tile_cycle(ant.row, ant.col)?;
        Ok(())
    }

    /// This function is the main game process.
    /// If there is more than one ant, it will go through each ant,
    /// make each of them move according to their current direction, and change the tiles.
    /// Then it will print out a new iteration of the board to the user.
    /// If there's only one ant, it still does that but with only one.
    /// If there aren't any ants, the board remains unchanged.
    /// # Errors:
    /// This program will return an error if the ant_move function experiences an error.
    /// This can happen either if there's an invalid color on the board
    /// or if an invalid character is passed into the pattern.
    pub fn step(&mut self) -> Result<(), BoardError> {
        for a in 0..self.ants.len() {
            let mut ant = self.ants[a];
            match ant {
                None => continue,
                Some(ref mut a) => {
                    self.ant_move(a)?;
                }
            }
            self.ants[a] = ant;
        }
        self.print();
        Ok(())
    }

    /// This is the core loop of the game.
    /// Provided with a number of steps and an interval, it will continue endlessly.
    /// # Errors:
    /// This will return an error if the step() function returns an error.
    /// In particular, it just passes any errors through unchanged using the ? operator.
    pub fn gameloop(&mut self, steps: usize, interval: Duration) -> Result<(), BoardError> {
        //Credit for this line: minghan at https://stackoverflow.com/questions/34837011/
        print!("{}[2J", 27 as char);
        for _ in 0..steps {
            self.step()?;
            sleep(interval);
        }
        Ok(())
    }

    /// This is the prettyprinter for the whole grid.
    /// This code never returns an error, even if there aren't any ants.
    /// If there are multiple ants on the same tile
    /// Then this code will display the arrow corresponding to the one
    /// that appears earliest in the list of ants.
    pub fn print(&self) {
        let mut output = String::from("");
        for r in 0..self.rows {
            'cols: for c in 0..self.cols {
                for a in 0..self.ants.len() {
                    match self.ants[a] {
                        None => continue,
                        Some(ref ant) => {
                            if ant.row == r && ant.col == c {
                                match ant.direction {
                                    //left and right need two codepoints
                                    //but up and down only need one
                                    // unicode is. a system that sure does exist.
                                    Direction::Up => output.push('🔼'),
                                    Direction::Right => output.push_str("▶️ "),
                                    Direction::Down => output.push('🔽'),
                                    Direction::Left => output.push_str("◀️ "),
                                }
                                continue 'cols;
                            }
                        }
                    }
                }
                match self.board[c][r] {
                    0 => output.push('⬜'),
                    1 => output.push('⬛'),
                    2 => output.push('🟥'),
                    3 => output.push('🟨'),
                    4 => output.push('🟩'),
                    5 => output.push('🟦'),
                    6 => output.push('🟪'),
                    _ => todo!(),
                }
            }
            output.push('\n');
        }

        println!("{}", output);
    }
}
