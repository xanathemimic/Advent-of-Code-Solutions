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

//! Solutions to puzzles from day 1 of 2015.

use std::io::Read;
use crate::ByteIterator;

/// An [`Iterator`] over the floors visited by following the provided
/// instructions.
struct TraverseFloors<R>
where
    R: Read,
{
    bytes: ByteIterator<R>,
    floor: i64,
}

impl<R> TraverseFloors<R>
where
    R: Read,
{
    /// Start traversing a new set of instructions.
    pub fn new(reader: R) -> Self {
        Self {
            bytes: ByteIterator::new(reader),
            floor: 0,
        }
    }

    /// Consume the struct returning the floor the instructions led to.
    pub fn follow_to_end(self) -> String {
        self.last().unwrap_or(0).to_string()
    }

    /// Consume the struct returning when the instructions first lead to
    /// floor `target`. `None` is returned if `target` is never visited.
    pub fn follow_to_target(self, target: i64) -> Option<String> {
        for (count, floor) in self.enumerate() {
            if floor == target {
                return Some((count + 1).to_string())
            }
        }

        None
    }
}

impl<R> Iterator for TraverseFloors<R>
where
    R: Read,
{
    type Item = i64;

    fn next(&mut self) -> Option<Self::Item> {
        // Get the next byte
        let byte = match self.bytes.next() {
            Some(val) => val,
            None => return None,
        };

        // Go in the direction given by the byte
        match byte {
            0x28 => self.floor += 1, // 0x28 = "("
            0x29 => self.floor -= 1, // 0x29 = ")"
            _ => return None,
        }

        // Return the current floor
        Some(self.floor)
    }
}

/// Get the answer to part 1 of the day.
pub fn part1<R>(reader: R) -> String
where
    R: Read,
{
    let floors = TraverseFloors::new(reader);

    floors.follow_to_end()
}

/// Get the answer to part 2 of the day.
pub fn part2<R>(reader: R) -> String
where
    R: Read,
{
    let floors = TraverseFloors::new(reader);

    floors.follow_to_target(-1).unwrap_or("Never visited floor -1".to_string())
}

#[cfg(test)]
mod part1 {
    use super::*;

    #[test]
    fn test1() {
        let floor = part1("((()))".as_bytes());

        assert_eq!(floor, "0")
    }

    #[test]
    fn test2() {
        let floor = part1("(((".as_bytes());

        assert_eq!(floor, "3")
    }

    #[test]
    fn test3() {
        let floor = part1(")))".as_bytes());

        assert_eq!(floor, "-3")
    }
}

#[cfg(test)]
mod part2 {
    use super::*;

    #[test]
    fn test1() {
        let steps_taken = part2(")))".as_bytes());

        assert_eq!(steps_taken, "1")
    }

    #[test]
    fn test2() {
        let steps_taken = part2("((())))".as_bytes());

        assert_eq!(steps_taken, "7")
    }
}
