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

//! Solutions to puzzles from day 3 of 2015.

use std::{collections::HashMap, io::Read};
use crate::ByteIterator;

/// Santa and Robo-Santa.
///
/// They record how many times they have visited each house.
struct Santa {
    pos: Position,
    visited: HashMap<Position, u64>,
}

impl Santa {
    /// Create a new Santa.
    pub fn new() -> Self {
        let pos = Position::new(0, 0);

        // Record visiting the starting position
        let mut visited = HashMap::new();
        visited.insert(pos, 1);

        Self {
            pos,
            visited,
        }
    }

    /// Take a step in the given direction.
    pub fn take_step(&mut self, dir: Direction) {
        self.pos.take_step(dir);

        // Update visited locations
        let count = self.visited.get(&self.pos).unwrap_or(&0);
        self.visited.insert(self.pos, count + 1);
    }

    /// Get the number of visited houses.
    pub fn houses_visited(&self) -> usize {
        self.visited.len()
    }

    /// Merge another Santa's trip into this one's.
    pub fn merge_santa(&mut self, other: Santa) {
        for (key, value) in other.visited {
            let count = self.visited.get(&key).unwrap_or(&0);
            self.visited.insert(key, count + value);
        }
    }
}

/// The position of Santa.
#[derive(Hash, Eq, PartialEq, Copy, Clone)]
struct Position {
    x: i64,
    y: i64,
}

impl Position {
    pub fn new(x: i64, y: i64) -> Self {
        Self {
            x,
            y,
        }
    }

    /// Take a step in the given direction.
    pub fn take_step(&mut self, dir: Direction) {
        match dir {
            Direction::Up => self.y += 1,
            Direction::Down => self.y -= 1,
            Direction::Left => self.x -= 1,
            Direction::Right => self.x += 1,
        }
    }
}

/// The direction to take a step.
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

/// An [`Iterator`] over the directions to move according to the given
/// instructions.
struct Directions<R>
where
    R: Read,
{
    bytes: ByteIterator<R>,
}

impl<R> Directions<R>
where
    R: Read,
{
    pub fn new(reader: R) -> Self {
        Self {
            bytes: ByteIterator::new(reader),
        }
    }
}

impl<R> Iterator for Directions<R>
where
    R: Read,
{
    type Item = Direction;

    fn next(&mut self) -> Option<Self::Item> {
        // Get the next byte
        let byte = match self.bytes.next() {
            Some(val) => val,
            None => {
                // Return None if at an end of file
                return None;
            },
        };

        // Return direction according to the byte
        match byte {
            0x3C => { // "<"
                Some(Direction::Left)
            },
            0x3E => { // ">"
                Some(Direction::Right)
            },
            0x5E => { // "^"
                Some(Direction::Up)
            },
            0x76 => { // "v"
                Some(Direction::Down)
            },
            _ => None,
        }
        
    }
}

/// Get the answer to part 1 of the day.
pub fn part1<R>(reader: R) -> String
where
    R: Read,
{
    let directions = Directions::new(reader);
    let mut santa = Santa::new();

    // Have Santa follow the given instructions
    for dir in directions {
        santa.take_step(dir);
    }

    // Count the number of houses visited
    santa.houses_visited().to_string()
}

/// Get the answer to part 2 of the day.
pub fn part2<R>(reader: R) -> String
where
    R: Read,
{
    let directions = Directions::new(reader);
    let mut santa = Santa::new();
    let mut robo_santa = Santa::new();
    let mut santas_turn = true;

    // Have Santa and Robo-Santa take turns following the given instructions
    for dir in directions {
        if santas_turn {
            santa.take_step(dir);
        } else {
            robo_santa.take_step(dir);
        }

        // Switch whose turn it is next
        santas_turn = !santas_turn;
    }

    // Merge the Robo-Santa's records into Santa's
    santa.merge_santa(robo_santa);

    // Count the number of houses visited by both Santa and Robo-Santa
    santa.houses_visited().to_string()
}

#[cfg(test)]
mod part1 {
    use super::*;

    #[test]
    fn test1() {
        let visited = part1(">>><<<".as_bytes());

        assert_eq!(visited, "4")
    }

    #[test]
    fn test2() {
        let visited = part1("^v<>".as_bytes());

        assert_eq!(visited, "3")
    }

    #[test]
    fn test3() {
        let visited = part1("".as_bytes());

        assert_eq!(visited, "1")
    }
}

#[cfg(test)]
mod part2 {
    use super::*;

    #[test]
    fn test1() {
        let visited = part2(">>><<<".as_bytes());

        assert_eq!(visited, "4")
    }

    #[test]
    fn test2() {
        let visited = part2("^v<>".as_bytes());

        assert_eq!(visited, "5")
    }

    #[test]
    fn test3() {
        let visited = part2("".as_bytes());

        assert_eq!(visited, "1")
    }
}
