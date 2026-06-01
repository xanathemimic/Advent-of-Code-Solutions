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

//! The solutions to puzzles from 2015.

use std::{fs::File, io::BufReader};

pub mod day1;
pub mod day2;
pub mod day3;

/// An array containing the functions that find the answer to a given part.
pub const FUNCTIONS: [fn(BufReader<File>) -> String; 6] = [
    day1::part1, day1::part2,
    day2::part1, day2::part2,
    day3::part1, day3::part2,
];
