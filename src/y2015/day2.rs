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

//! Solutions to puzzles from day 2 of 2015.

use std::{cmp::min, io::Read};
use crate::ByteIterator;

/// An [`Iterator`] over the presents that enter the elf's present wrapping
/// factory.
struct PresentSource<R>
where
    R: Read,
{
    bytes: ByteIterator<R>,
}

impl<R> PresentSource<R>
where
    R: Read,
{
    pub fn new(reader: R) -> Self {
        Self {
            bytes: ByteIterator::new(reader),
        }
    }
}

impl<R> Iterator for PresentSource<R>
where
    R: Read,
{
    type Item = Present;
    
    fn next(&mut self) -> Option<Self::Item> {
        let mut length_buffer = 0;
        let mut width_buffer = 0;
        let mut height_buffer = 0;
        let mut num_count = 0;
        
        loop {
            // Get the next byte
            let byte = match self.bytes.next() {
                Some(val) => val,
                None => {
                    // If all buffers are not equal to 0, the last line lacks a
                    // trailing `\n` and/or `\r`. Therefore, construct and
                    // return the final `Dimensions`.
                    if length_buffer != 0 &&
                        width_buffer != 0 &&
                        height_buffer != 0
                    {
                        let present = Present::new(
                            length_buffer,
                            width_buffer,
                            height_buffer
                        );

                        return Some(present);
                    }

                    // Otherwise, return None if at an end of file
                    return None;
                },
            };

            // Handle current byte
            match byte {
                0x30..0x40 => { // digits 0 - 9
                    let current_buffer: &mut u64;

                    match num_count {
                        0 => current_buffer = &mut length_buffer,
                        1 => current_buffer = &mut width_buffer,
                        2 => current_buffer = &mut height_buffer,
                        _ => panic!("unknown num_count"),
                    }

                    // Convert byte to a number between 0 - 9
                    let value = (byte - 0x30) as u64;

                    // "Append" value onto the end of the current buffer
                    *current_buffer *= 10;
                    *current_buffer += value;
                }
                0x78 => { // "x"
                    // Start using the next buffer
                    num_count += 1;
                },
                0x0A | 0x0D => { // LR (\n) or CR (\r)
                    // If all buffers still equal 0, reader is at the end of the
                    // last line. Therefore, do nothing.
                    if length_buffer == 0 &&
                        width_buffer == 0 &&
                        height_buffer == 0
                    {
                        return None;
                    }

                    // At the end of each line all buffers contain their values
                    // Therefore, construct and return a `Present`
                    let present = Present::new(
                        length_buffer,
                        width_buffer,
                        height_buffer
                    );

                    return Some(present);
                },
                _ => panic!("unknown byte: {:02X}", byte),
            }
        }
    }
}

/// A present being wrapped at the elf's present wrapping factory.
struct Present {
    length: u64,
    width: u64,
    height: u64,
}

impl Present {
    /// Create a new present.
    pub fn new(length: u64, width: u64, height: u64) -> Self {
        Self {
            length,
            width,
            height,
        }
    }

    /// Get the first side's area.
    fn side1_area(&self) -> u64 {
        self.length * self.width
    }

    /// Get the second side's area.
    fn side2_area(&self) -> u64 {
        self.width * self.height
    }

    /// Get the third side's area.
    fn side3_area(&self) -> u64 {
        self.height * self.length
    }

    /// Get the first side's perimeter.
    fn side1_perimeter(&self) -> u64 {
        2 * self.length + 2 * self.width
    }

    /// Get the second side's perimeter.
    fn side2_perimeter(&self) -> u64 {
        2 * self.width + 2 * self.height
    }

    /// Get the third side's perimeter.
    fn side3_perimeter(&self) -> u64 {
        2 * self.height + 2 * self.length
    }

    /// Calculate the surface area of the present.
    pub fn surface_area(&self) -> u64 {
        2 * self.side1_area() + 2 * self.side2_area() + 2 * self.side3_area()
    }

    /// Calculate the amount of extra paper needed for the present.
    pub fn extra_paper(&self) -> u64 {
        let area1 = self.side1_area();
        let area2 = self.side2_area();
        let area3 = self.side3_area();

        min(area1, min(area2, area3))
    }

    /// Calculate the shortest distance around the present.
    pub fn min_perimeter(&self) -> u64 {
        let perimeter1 = self.side1_perimeter();
        let perimeter2 = self.side2_perimeter();
        let perimeter3 = self.side3_perimeter();

        min(perimeter1, min(perimeter2, perimeter3))
    }

    /// Calculate the amount of extra ribbon needed for the present.
    pub fn extra_ribbon(&self) -> u64 {
        self.length * self.width * self.height
    }
}

/// Get the answer to part 1 of the day.
pub fn part1<R>(reader: R) -> String
where
    R: Read,
{
    let present_source = PresentSource::new(reader);

    let mut total_paper = 0;

    for present in present_source {
        total_paper += present.surface_area() + present.extra_paper();
    }

    total_paper.to_string()
}

/// Get the answer to part 2 of the day.
pub fn part2<R>(reader: R) -> String
where
    R: Read,
{
    let present_source = PresentSource::new(reader);

    let mut total_ribbon = 0;

    for present in present_source {
        total_ribbon += present.min_perimeter() + present.extra_ribbon();
    }

    total_ribbon.to_string()
}

#[cfg(test)]
mod part1 {
    use super::*;

    #[test]
    fn test1() {
        // length = 5, width = 5, height = 5
        let paper = part1("5x5x5".as_bytes());

        assert_eq!(paper, "175");
    }

    #[test]
    fn test2() {
        // length = 4, width = 8, height = 16
        let paper = part1("4x8x16".as_bytes());

        assert_eq!(paper, "480");
    }

    #[test]
    fn test3() {
        let presents = "5x5x5\n4x8x16".as_bytes();
        let paper = part1(presents);

        assert_eq!(paper, "655");
    }
}

#[cfg(test)]
mod part2 {
    use super::*;

    #[test]
    fn test1() {
        // length = 5, width = 5, height = 5
        let ribbon = part2("5x5x5".as_bytes());

        assert_eq!(ribbon, "145")
    }

    #[test]
    fn test2() {
        // length = 4, width = 8, height = 16
        let ribbon = part2("4x8x16".as_bytes());

        assert_eq!(ribbon, "536")
    }

    #[test]
    fn test3() {
        let presents = "5x5x5\n4x8x16".as_bytes();
        let ribbon = part2(presents);

        assert_eq!(ribbon, "681")
    }
}
