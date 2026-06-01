// This file is part of a set solutions to the Advent of Code
// 
// Copyright (C) 2026 xanathemimic (xanathemimic@proton.me).
// 
// This program is free software: you can redistribute it and/or modify it
// under the terms of the GNU General Public License as published by the
// Free Software Foundation, either version 3 of the License,
// or (at your option) any later version.
// 
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU General Public License for more details.
// 
// You should have received a copy of the GNU General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

use std::{env, fs::File, io::{BufReader, ErrorKind}, path::PathBuf, process::exit};

use advent::{DEFAULT_DATA_PATH, ErrorType, choose_data_file_path};

#[doc(hidden)]
const USAGE: &str = r#"Usage: cli YEAR DAY PART [OPTIONS]
Calculate the solution to an Advent of Code puzzle.

The solution to calculate is determined by the given YEAR, DAY, and PART.
YEAR is a year Advent of Code was run. DAY is the DAYth puzzle in YEAR. PART is
the PARTth puzzle of DAY. E.g., YEAR=2015, DAY=5, PART=2 gives the solution for
puzzle 2 on day 5 in 2015.

By default, or when the -d flat is set, the day's puzzle input is searched for
inside a directory. The default directory searched is located at `data` at the
same location as the executable.

The contents of the data directory should be formatted as follows, replacing
[year number] with a four digit year (e.g., 2015):
- data
  - [year number]
    - day1.txt
    - day2.txt
    - etc...

Options:
  -c                             Colourize the output.
  -d, --dir, --directory PATH    Search for the chosen day's puzzle input in the
                                 directory at PATH.
  -f, --file PATH                Use PATH as the chosen day's puzzle input.
  -h, --help                     Display this message and exit."#;

/// Contains the arguments given to the program after they are parsed.
struct Args {
    year: u16,
    day: u8,
    part: u8,
    dir_path: Option<PathBuf>,
    file_path: Option<PathBuf>,
    colourize: bool,
}

impl Args {
    /// Parse the arguments given to the program.
    pub fn new() -> Self {
        let mut year = None;
        let mut day = None;
        let mut part = None;

        let mut dir_path = None;
        let mut file_path = None;

        let mut colourize = None;

        let mut args = env::args();

        // Consume the first arg (the executable name)
        args.next();

        loop {
            // Get the next arg
            let arg = match args.next() {
                Some(val) => val,
                None => break,
            };

            // Handle the arg
            match arg.as_str() {
                "-f" | "--file" => {
                    // Get the file path to use
                    file_path = match args.next() {
                        Some(val) => {
                            Some(PathBuf::from(val))
                        },
                        None => panic!("no value given for flag -f"),
                    }
                },
                "-d" | "--dir" | "--directory" => {
                    // Get the directory path to use
                    dir_path = match args.next() {
                        Some(val) => {
                            Some(PathBuf::from(val))
                        },
                        None => panic!("no value given for flag -d"),
                    }
                },
                "-c" => colourize = Some(true),
                "-h" | "--help" => {
                    show_usage();
                    exit(0);
                }
                _ => {
                    // Use the first three non-flag arguments
                    if let None = year {
                        year = match u16::from_str_radix(&arg, 10) {
                            Ok(val) => Some(val),
                            Err(_) => show_usage_error("failed to parse year", false),
                        };
                    } else if let None = day {
                        day = match u8::from_str_radix(&arg, 10) {
                            Ok(val) => Some(val),
                            Err(_) => show_usage_error("failed to parse day", false),
                        };
                    } else if let None = part {
                        part = match u8::from_str_radix(&arg, 10) {
                            Ok(val) => Some(val),
                            Err(_) => show_usage_error("failed to parse part", false),
                        };
                    } else {
                        show_usage_error("too many arguments were given", false);
                    }
                }
            }
        }

        // Check required positional arguments were given
        let year = match year {
            Some(val) => val,
            None => show_usage_error("year not given", false),
        };

        let day = match day {
            Some(val) => val,
            None => show_usage_error("day not given", false),
        };

        let part = match part {
            Some(val) => val,
            None => show_usage_error("part not given", false),
        };

        Self {
            year,
            day,
            part,
            dir_path,
            file_path,
            colourize: colourize.unwrap_or(false),
        }
    }
}

pub fn main() {
    let args = Args::new();

    println!("Calculating Advent of Code Solution");
    if args.colourize {
        println!("Answering \x1b[36mYear {}, Day {}, Part {}\x1b[0m", args.year, args.day, args.part);
    } else {
        println!("Answering Year {}, Day {}, Part {}", args.year, args.day, args.part);
    }

    // Check if args caused errors
    let answer = match get_answer(&args) {
        Ok(val) => val,
        Err(err) => args_error(err, &args),
    };

    if args.colourize {
        println!("Answer Found: \x1b[32m{}\x1b[0m", answer);
    } else {
        println!("Answer Found: {}", answer);
    }
}

fn get_answer(args: &Args) -> Result<String, ErrorType> {
    // Decide the path to the day's input file
    let path = match choose_data_file_path(
        args.file_path.clone(),
        args.dir_path.clone(),
        args.year,
        args.day
    ) {
        Ok(val) => val,
        Err(err) => match err.kind() {
            ErrorKind::NotFound => show_usage_error(&format!("nothing present at default location '{}'", DEFAULT_DATA_PATH), args.colourize),
            ErrorKind::PermissionDenied => show_usage_error(&format!("cannot access default location '{}', permission denied", DEFAULT_DATA_PATH), args.colourize),
            _ => show_usage_error(&format!("unknown error occured inspecting default location '{}'", DEFAULT_DATA_PATH), args.colourize),
        },
    };

    if args.colourize {
        println!("Loading Data File \x1b[35m{:?}\x1b[0m", path);
    } else {
        println!("Loading Data File {:?}", path);
    }
    
    // Check IO errors
    let file = match File::open(&path) {
        Ok(val) => val,
        Err(err) => io_error(err, &path, args.colourize)
    };

    let reader = BufReader::new(file);

    advent::get_answer(args.year, args.day, args.part, reader)
}

/// Handle errors from bad arguments.
fn args_error(error: ErrorType, args: &Args) -> ! {
    let message: String;

    match error {
        ErrorType::BadPart => message = format!("unknown part '{}'", args.part),
        ErrorType::BadDay => message = format!("unknown day '{}'", args.day),
        ErrorType::BadYear => message = format!("unknown year '{}'", args.year),
        ErrorType::NotImplemented => message = format!("solution not yet implemented"),
    }

    show_error(&format!("{}, cannot provide answer", message), args.colourize);

    exit(1);
}

/// Handle errors from attempting to open a file.
fn io_error(error: std::io::Error, path: &PathBuf, colourize: bool) -> ! {
    let message: String;

    match error.kind() {
        ErrorKind::NotFound => message = format!("data file not found at {:?}", path),
        ErrorKind::PermissionDenied => message = format!("cannot access data file at {:?}, permission denied", path),
        _ => message = format!("unknown error occured opening file at {:?}", path),
    }

    show_error(&format!("{}, cannot provide answer", message), colourize);

    exit(1);
}

/// Show the program's usage message.
pub fn show_usage() {
    println!("{}", USAGE);
}

/// Show an error message.
pub fn show_error(error: &str, colourize: bool) {
    if colourize {
        println!("\x1b[31mError: {}\x1b[0m", error);
    } else {
        println!("Error: {}", error);
    }
}

/// Show the program's usage message with an error message.
/// Closes the program when called with an exit code of `1`.
pub fn show_usage_error(error: &str, colourize: bool) -> ! {
    show_error(error, colourize);
    show_usage();
    exit(1);
}
