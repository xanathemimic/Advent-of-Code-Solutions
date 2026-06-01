Solutions to the [Advent of Code](https://adventofcode.com/about) programming puzzles.

This crate contains my solutions to the Advent of Code series of programming puzzle. Additionally, an interface to implement your own solutions and a system to read puzzle input from local files are also included.

The binary `cli` can be used to find puzzle answers using my solutions. Instead of just providing this binary with your puzzle inputs (which would be no fun), you should make a copy of it that finds puzzle answers using your own solutions.

Generate and see the crate documentation for more information on how to do this.

## Usage
### Run Included Binary
To run the included binary `cli` run one of the following commands while in this directory.

- `cargo run -- year day part` if no other binary has been created
- `cargo run --bin cli -- year day part` if another binary has been created

Replace `year day part` with `-h` or `--help` to get detailed usage information.

### Read Crate documentation
Crate documentation needs to be locally generated before it can be read. This can be done with the following commands.

- `cargo doc --open` to generate the docs and open them in your default browser
- `cargo doc` to only generate the docs. Docs already open need to be refreshed so the new version can be seen

## License
The contents of this crate are licensed under the GNU GPL v3 or any later version as described below.

Copyright (C) xanathemimic (xanathemimic@proton.me)

This program is free software: you can redistribute it and/or modify it under the terms of the GNU General Public License as published by the Free Software Foundation, either version 3 of the License, or (at your option) any later version.

This program is distributed in the hope that it will be useful, but WITHOUT ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for more details.

You should have received a copy of the GNU General Public License along with this program within a file entitled COPYING. If not, see <https://www.gnu.org/licenses/>.
