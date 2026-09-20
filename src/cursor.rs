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

use std::io::{self, Write};

use crate::util::{CSI, write_all};

/// Cursor movement.
///
/// This trait has methods which allow the cursor to be moved more expressively
/// by the program than it would be otherwise. It is automatically implemented
/// for any type implementing [`Write`].
///
/// Internally, the default implementation writes [ANSI escape codes] to the 
/// writer. Because of this, this will not actually move any cursor for non-tty
/// writers, like [`Vec<T>`], just write the escape code.
///
/// Note: This implementation of [`CursorControls`] does not attempt to do any
/// buffering so if you use these methods directly on a [`File`][std::fs::File]
/// for example, there may be more system calls than you might like. To fix 
/// this, you can use a [`BufWriter`][io::BufWriter].
///
/// [ANSI escape codes]: <https://gist.github.com/fnky/458719343aabd01cfb17a3a4f7296797>
pub trait CursorControls {
	/// Provides the [`Write`] implementation that is used by the 
	/// implementations of the provided methods of this trait. 
	/// 
	/// This is used instead of making `Write` a trait bound on 
	/// [`CursorControls`] to allow wrapper types wrapping a writer with a 
	/// custom `CursorControls` implementation (to track cursor position, etc) 
	/// to not have to implement `Write`. This is because, currently, any 
	/// writer is tied to the blanket implementation of `CursorControls` 
	/// provided in this module.
	/// 
	/// A cleaner solution would be to use specialisation but that feature 
	/// isn't yet stable (or sound when used with lifetimes). When it is sound 
	/// and stable however, a solution using specialisation could be released 
	/// in a later major release of this crate.
	fn writer(&mut self) -> impl Write;
	
	/// Moves the cursor to the top-left corner of the screen.
	///
	/// This is the same as doing <code>[go_to_pos](0, 0)</code>.
	///
	/// [go_to_pos]: CursorControls::go_to_pos
	fn go_to_home(&mut self) -> io::Result<()> {
		self.writer().write_all(b"\x1b[H")
	}

	/// Moves the cursor to the specified line and column.
	///
	/// The `line` and `column` arguments are 0-based. This means a position of
	/// (0, 0) is the top-left corner of the terminal.
	fn go_to_pos(&mut self, line: u16, column: u16) -> io::Result<()> {
		// the actual escape code used for this is 1-based, not 0-based, so we
		// have to add 1 to the values provided
		write_all!(&mut self.writer(),
			CSI,
			line + 1,
			b";",
			column + 1,
			b"H",
		);

		Ok(())
	}

	/// Moves the cursor `n` lines up.
	fn move_up(&mut self, n: u16) -> io::Result<()> {
		write_all!(&mut self.writer(),
			CSI,
			n,
			b"A",
		);

		Ok(())
	}

	/// Moves the cursor `n` lines down.
	fn move_down(&mut self, n: u16) -> io::Result<()> {
		write_all!(&mut self.writer(),
			CSI,
			n,
			b"B",
		);

		Ok(())
	}

	/// Moves the cursor `n` columns right.
	fn move_right(&mut self, n: u16) -> io::Result<()> {
		write_all!(&mut self.writer(),
			CSI,
			n,
			b"C",
		);

		Ok(())
	}

	/// Moves the cursor `n` columns left.
	fn move_left(&mut self, n: u16) -> io::Result<()> {
		write_all!(&mut self.writer(),
			CSI,
			n,
			b"D",
		);

		Ok(())
	}

	/// Moves the cursor to the start of the `n`th line down from the cursor.
	fn go_to_next_line(&mut self, n: u16) -> io::Result<()> {
		write_all!(&mut self.writer(),
			CSI,
			n,
			b"E",
		);

		Ok(())
	}

	/// Moves the cursor to the start of the `n`th line up from the cursor.
	fn go_to_prev_line(&mut self, n: u16) -> io::Result<()> {
		write_all!(&mut self.writer(),
			CSI,
			n,
			b"F"
		);

		Ok(())
	}

	/// Moves the cursor to the specified column.
	fn go_to_column(&mut self, n: u16) -> io::Result<()> {
		write_all!(&mut self.writer(),
			CSI,
			n,
			b"G"
		);

		Ok(())
	}
}


impl<W: Write> CursorControls for W {
	fn writer(&mut self) -> impl Write {
		self
	}
}

#[cfg(test)]
mod cursor_controls_tests {
	use super::CursorControls;

	use std::io::{self, Write};

	#[test]
	fn test_go_to_home() -> io::Result<()> {
		let mut buf: Vec<u8> = Vec::new();

		buf.go_to_home()?;

		assert_eq!(buf, b"\x1b[H");

		Ok(())
	}

	#[test]
	fn test_go_to_pos() -> io::Result<()> {
		let mut buf: Vec<u8> = Vec::new();

		buf.go_to_pos(0, 0)?;

		buf.write_all(b"hello")?;

		buf.go_to_pos(5, 2)?;

		buf.write_all(b"world")?;

		eprintln!("buf = {}", buf.escape_ascii());
		assert_eq!(buf, b"\x1b[1;1Hhello\x1b[6;3Hworld");

		Ok(())
	}
}