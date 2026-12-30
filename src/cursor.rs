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

use core::ascii::Char as AsciiChar;
use std::io::{self, Write};

use crate::{format_u16, as_ascii};

pub trait CursorControls {
	fn go_to(&mut self, pos: Position) -> io::Result<()>;
    
    fn go_to_column(&mut self, col: Column) -> io::Result<()>;

	fn move_up(&mut self, n: MoveUp) -> io::Result<()>;

	fn move_down(&mut self, n: MoveDown) -> io::Result<()>;

	fn move_right(&mut self, n: MoveRight) -> io::Result<()>;

	fn move_left(&mut self, n: MoveLeft) -> io::Result<()>;
    
    fn go_to_next_line(&mut self, n: GoToNextLine) -> io::Result<()>;
    
    fn go_to_prev_line(&mut self, n: GoToPrevLine) -> io::Result<()>;
}

impl<W: Write> CursorControls for W {
	#[inline]
	fn go_to(&mut self, pos: Position) -> io::Result<()> {
		self.write_all(pos.escape_code().as_bytes())
	}
    
    #[inline]
    fn go_to_column(&mut self, col: Column) -> io::Result<()> {
        self.write_all(col.escape_code().as_bytes())
    }

	#[inline]
	fn move_up(&mut self, n: MoveUp) -> io::Result<()> {
		self.write_all(n.escape_code().as_bytes())
	}

	#[inline]
	fn move_down(&mut self, n: MoveDown) -> io::Result<()> {
		self.write_all(n.escape_code().as_bytes())
	}

	#[inline]
	fn move_right(&mut self, n: MoveRight) -> io::Result<()> {
		self.write_all(n.escape_code().as_bytes())
	}

	#[inline]
	fn move_left(&mut self, n: MoveLeft) -> io::Result<()> {
		self.write_all(n.escape_code().as_bytes())
	}

	#[inline]
	fn go_to_next_line(&mut self, n: GoToNextLine) -> io::Result<()> {
        self.write_all(n.escape_code().as_bytes())
    }
    
    #[inline]
    fn go_to_prev_line(&mut self, n: GoToPrevLine) -> io::Result<()> {
        self.write_all(n.escape_code().as_bytes())
    }
}

macro_rules! define_cursor_cmd {
	(
		$(#[$($attrs:meta)*])*
		$vis:vis struct $name:ident<$len:literal> {$(

			$(#[$($fn_attrs:meta)*])*
			$fn_vis:vis $(const $($const_:lifetime)?)? fn $fn_name:ident $(<$($generics:tt)*>)? ($(
				$fn_arg_name:ident: $fn_arg_ty:ty
			),*) -> $fn_return:ty $fn_impl:block

		)*}

		$(
			$(#[$($default_impl_attrs:tt)*])*
			impl Default {
				$(#[$($default_impl_func_attrs:tt)*])*
				$default_impl_func:path
			}
		)?
	) => {
		$(#[$($attrs)*])*
		$vis struct $name {
			buf: [core::ascii::Char; $len],
			len: u8,
		}

		impl $name {
			$(
				$(#[$($fn_attrs)*])*
				$fn_vis $(const $($const_)?)? fn $fn_name($(
					$fn_arg_name: $fn_arg_ty,
				)*) -> $fn_return $fn_impl
			)*

			#[inline]
			const fn escape_code(&self) -> &[core::ascii::Char] {
				self.buf.split_at(self.len as usize).0
			}
		}

		$(
			$(#[$($default_impl_attrs)*])*
			impl Default for $name {
				$(#[$($default_impl_func_attrs)*])*
				#[inline]
				fn default() -> Self {
					$default_impl_func()
				}
			}
		)?
	};
}

define_cursor_cmd! {
	/// A position on a terminal screen.
	///
	/// This struct is meant to be used with [`CursorControls::go_to()`].
	//
	// This does not actually store the line and column of the position on the
	// terminal directly. Instead, it stores the escape code needed to move the
	// cursor to a specific terminal cell.
	//
	// When `Position::new(line, column)` is called, it formats the line and column
	// into an escape sequence in the form ' \x1b [ <line> ; <column> H ' (spaces
	// added for clarity).
	pub struct Position<14> {
		/// Create a new position, in terminal cells. `line` and `column` are
		/// 0-based – (0, 0) is the top right corner of the terminal.
		pub const fn new(line: u16, column: u16) -> Self {

			let mut buf: [AsciiChar; 14] = *as_ascii!(b"\x1b[H\0\0\0\0\0\0\0\0\0\0\0");
			let mut len = 2;

			len += format_u16(line + 1, buf.split_at_mut(len).1);

			buf[len] = AsciiChar::Semicolon;
			len += 1;

			len += format_u16(column + 1, buf.split_at_mut(len).1);

			buf[len] = AsciiChar::CapitalH;
			len += 1;

			Self {
				// SAFETY: `AsciiChar` has the same representation as a `u8` so `[AsciiChar; 14]` 
				// must have the same representation as `[u8; 14]`
				buf,
				len: len as u8,
			}
		}

		/// Create a new position representing the 'home' position – the top-left
		/// corner of the terminal window.
		#[inline]
		pub const fn home() -> Self {
			Self {
				buf: *as_ascii!(b"\x1b[H\0\0\0\0\0\0\0\0\0\0\0"),
				len: 3,
			}
		}
	}

	impl Default {
		/// Same as [`Position::home()`].
		Self::home
	}
}

const fn by_n_impl(n: u16, code: AsciiChar) -> ([AsciiChar; 8], usize) {
	let mut buf: [AsciiChar; 8] = *as_ascii!(b"\x1b[\0\0\0\0\0\0");
	let mut len: usize = 2;

	len += format_u16(n, buf.split_at_mut(len).1);

	buf[len] = code;
	len += 1;

	(buf, len)
}

define_cursor_cmd! {
    pub struct Column<8> {
		#[inline]
		pub const fn start() -> Self {
			Self {
				buf: *as_ascii!(b"\x1b[G\0\0\0\0\0"),
				len: 3,
			}
		}
        
        #[inline]
		pub const fn n(n: u16) -> Self {
			let (buf, len) = by_n_impl(n, as_ascii!(b'G'));
			Self {
				buf,
				len: len as u8,
			}
		}
	}
    
    impl Default {
        /// Same as [`Self::start()`]
        Self::start
    }
}

define_cursor_cmd! {
	pub struct MoveUp<8> {
		#[inline]
		pub const fn by_one() -> Self {
			Self {
				buf: *as_ascii!(b"\x1b[A\0\0\0\0\0"),
				len: 3,
			}
		}

		pub const fn by_n(n: u16) -> Self {
			let (buf, len) = by_n_impl(n, as_ascii!(b'A'));
			Self {
				buf,
				len: len as u8,
			}
		}
	}

	impl Default {
		/// Same as [`Self::by_one()`]
		Self::by_one
	}
}

define_cursor_cmd! {
	pub struct MoveDown<8> {
		#[inline]
		pub const fn by_one() -> Self {
			Self {
				buf: *as_ascii!(b"\x1b[B\0\0\0\0\0"),
				len: 3,
			}
		}
        
        #[inline]
		pub const fn by_n(n: u16) -> Self {
			let (buf, len) = by_n_impl(n, as_ascii!(b'B'));
			Self {
				buf,
				len: len as u8,
			}
		}
	}

	impl Default {
		/// Same as [`Self::by_one`].
		Self::by_one
	}
}

define_cursor_cmd! {
	pub struct MoveRight<8> {
		#[inline]
		pub const fn by_one() -> Self {
			Self {
				buf: *as_ascii!(b"\x1b[C\0\0\0\0\0"),
				len: 3,
			}
		}
        
        #[inline]
		pub const fn by_n(n: u16) -> Self {
			let (buf, len) = by_n_impl(n, as_ascii!(b'C'));
			Self {
				buf,
				len: len as u8,
			}
		}
	}
    
    impl Default {
		/// Same as [`Self::by_one`].
		Self::by_one
	}
}

define_cursor_cmd! {
	pub struct MoveLeft<8> {
		#[inline]
		pub const fn by_one() -> Self {
			Self {
				buf: *as_ascii!(b"\x1b[D\0\0\0\0\0"),
				len: 3,
			}
		}
        
        #[inline]
		pub const fn by_n(n: u16) -> Self {
			let (buf, len) = by_n_impl(n, as_ascii!(b'D'));
			Self {
				buf,
				len: len as u8,
			}
		}
	}
    
    impl Default {
		/// Same as [`Self::by_one`].
		Self::by_one
	}
}

define_cursor_cmd! {
    pub struct GoToNextLine<8> {
        #[inline]
        pub const fn one_line_down() -> Self {
            Self {
                buf: *as_ascii!(b"\x1b[E\0\0\0\0\0"),
                len: 3,
            }
        }
        
        #[inline]
        pub const fn n_lines_down(n: u16) -> Self {
            let (buf, len) = by_n_impl(n, as_ascii!(b'E'));
            Self {
                buf,
                len: len as u8,
            }
        }
    }
    
    impl Default {
		/// Same as [`Self::one_line_down`].
		Self::one_line_down
	}
}

define_cursor_cmd! {
    pub struct GoToPrevLine<8> {
        #[inline]
        pub const fn one_line_up() -> Self {
            Self {
                buf: *as_ascii!(b"\x1b[E\0\0\0\0\0"),
                len: 3,
            }
        }
        
        #[inline]
        pub const fn n_lines_up(n: u16) -> Self {
            let (buf, len) = by_n_impl(n, as_ascii!(b'E'));
            Self {
                buf,
                len: len as u8,
            }
        }
    }
    
    impl Default {
		/// Same as [`Self::one_line_up`].
		Self::one_line_up
	}
}
