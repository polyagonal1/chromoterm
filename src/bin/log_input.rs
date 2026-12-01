/*
    chromoterm – terminal manipulation library
    Copyright (C) 2026  @polyagonal1

    This program is free software: you can redistribute it and/or modify
    it under the terms of the GNU General Public License as published by
    the Free Software Foundation, either version 3 of the License, or
    (at your option) any later version.

    This program is distributed in the hope that it will be useful,
    but WITHOUT ANY WARRANTY; without even the implied warranty of
    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
    GNU General Public License for more details.

    You should have received a copy of the GNU General Public License
    along with this program.  If not, see <https://www.gnu.org/licenses/>
*/

use std::{
	io::{self, Read, Write},
	error,
};

use chromoterm::termios::{
	TerminalMode, LocalModes,
	SpecialCodeIndex,
};

fn main() -> Result<(), Box<dyn error::Error>> {
	let mut stdin = io::stdin().lock();
	let mut stdout = io::stdout().lock();

	let original_mode = TerminalMode::get_current()?;

	let mut new_mode = original_mode.clone();
	new_mode.local_modes &=
		!LocalModes::ICANON & // make input available byte-by-byte
		!LocalModes::IEXTEN & // disable any input processing that may occur
		!LocalModes::ECHO // disable character echoing
		// !LocalModes::ISIG // disable signals like Ctrl-C, Ctrl-Z, etc
	;

	new_mode.special_codes[SpecialCodeIndex::VINTR] = 0x00;

	let guard = new_mode.set_as_current(None)?;

	dbg!(TerminalMode::get_current());

	loop {
		let mut buf: [u8; 1] = [0; 1];

		stdin.read(&mut buf)?;

		if buf[0] == b'!'  {
			break;
		} else if buf[0] != 0 {
			let byte = buf[0];
			write!(stdout, "{:<5} {byte:?}\r\n", byte.escape_ascii())?;
			stdout.flush()?;
		}
	}

	new_mode.special_codes[SpecialCodeIndex::VINTR] = 0x03;

	drop(guard);

	let guard2 = new_mode.set_as_current(None)?;
	dbg!(new_mode);
	dbg!(TerminalMode::get_current());

	loop {
		let mut buf: [u8; 1] = [0; 1];

		stdin.read(&mut buf)?;

		if buf[0] == b'!'  {
			break;
		} else if buf[0] != 0 {
			let byte = buf[0];
			write!(stdout, "{:<5} {byte:?}\r\n", byte.escape_ascii())?;
			stdout.flush()?;
		}
	}

	drop(guard2);

	Ok(())
}