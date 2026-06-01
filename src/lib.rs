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

// Use the README as the crate documentation
#![doc = include_str!("./../README.md")]

// Linting
#![warn(missing_docs)]

// Modules
pub mod y2015;

// Imports
use std::{fs::File, io::{self, BufReader, Read}, path::PathBuf};

/// The default path to find each day's input at.
pub const DEFAULT_DATA_PATH: &str = "./data";

/// The type of error preventing a solution from being calculated.
pub enum ErrorType {
    /// Unknown part.
    BadPart,
    /// Unknown day.
    BadDay,
    /// Unknown year.
    BadYear,
    /// Part not implemented.
    NotImplemented,
}

/// An [`Iterator`] over the bytes of a reader.
///
/// Unlike [`Read::bytes()`] this iterator gives [`None`] when an error occurs
/// as well as when an end of file is reached.
pub struct ByteIterator<R>
where
    R: Read,
{
    reader: R,
}

impl<R> ByteIterator<R>
where
    R: Read,
{
    /// Create a new iterator.
    pub fn new(reader: R) -> Self {
        Self {
            reader,
        }
    }
}

impl<R> Iterator for ByteIterator<R>
where
    R: Read,
{
    type Item = u8;

    fn next(&mut self) -> Option<Self::Item> {
        let mut byte = [0];

        // Get the next byte from the reader
        match self.reader.read(&mut byte) {
            Ok(val) => {
                if val == 0 {
                    // Return None if at an end of file
                    return None;
                }
            },
            // Return None if an error occurs
            Err(_) => return None,
        }

        Some(byte[0])
    }
}

/// Get the answer for the given `part` of the given `day` in the given `year`.
///
/// The given `reader` is used as the input for the selected part.
pub fn get_answer(year: u16, day: u8, part: u8, reader: BufReader<File>) -> Result<String, ErrorType> {
    // Check that the given year, day, and part are within the expected range
    if !valid_year(year) {
        return Err(ErrorType::BadYear);
    }

    if !valid_day(year, day) {
        return Err(ErrorType::BadDay);
    }

    if !valid_part(part) {
        return Err(ErrorType::BadPart);
    }

    // Get the functions for the given year
    let functions: Vec<fn(BufReader<File>) -> String>;
    functions = match year {
        2015 => y2015::FUNCTIONS.to_vec(),
        _ => Vec::new(),
    };

    let day_index = (day as usize - 1) * 2;
    let full_index = day_index + part as usize - 1;

    // Check if the given part is implemented
    if full_index >= functions.len() {
        return Err(ErrorType::NotImplemented);
    }

    // Calculate the given part's solution
    Ok(functions[full_index](reader))
}

/// Check that the provided `year` is within the expected range.
pub fn valid_year(year: u16) -> bool {
    // Year can be from 2015 to 2025
    year >= 2015 && year <= 2025
}

/// Check that the provided `day` is within the expected range.
pub fn valid_day(year: u16, day: u8) -> bool {
    // Day can be from 1 to 25 before 2025 and from 1 to 12 afterwards
    (year <= 2025 && day <= 25) || (year > 2025 && day <= 12)
}

/// Check that the provided `part` is within the expected range.
pub fn valid_part(part: u8) -> bool {
    // Part can be 1 or 2
    part <= 2
}

/// Decide what data file to use based on the given arguments.
///
/// The decision is made in this order:
/// 1. If provided a file path, use it
/// 2. If provided a directory, use the correct file within it
/// 3. If the default path is a file, use it
/// 4. If the default path is a directory, use the correct file within it
pub fn choose_data_file_path(
    file_path: Option<PathBuf>,
    dir_path: Option<PathBuf>,
    year: u16,
    day: u8,
) -> io::Result<PathBuf> {
    // 1. Use the provided file path if given
    if let Some(val) = file_path {
        return Ok(val);
    }

    // 2. If provided a directory, use the correct file within it
    if let Some(mut val) = dir_path {
        resolve_file_in_dir(&mut val, year, day);

        return Ok(val);
    }

    let mut default_path = PathBuf::from(DEFAULT_DATA_PATH);
    
    // Decide how to treat the default path
    if default_path.metadata()?.is_file() {
        // 3. Use the default path if it is a file
        return Ok(default_path);
    } else {
        // 4. If the default path is a directory, use the correct file within it
        resolve_file_in_dir(&mut default_path, year, day);

        return Ok(default_path);
    }
}

/// Mutate `dir_path` so it is the path to the given day's input and not a
/// directory.
fn resolve_file_in_dir(dir_path: &mut PathBuf, year: u16, day: u8) {
    let file_part = format!("{}/day{}.txt", year, day);
    
    dir_path.push(file_part);
}
