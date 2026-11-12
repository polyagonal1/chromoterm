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

//! API for enabling and disabling raw mode. 
//! 
//! If you want a lower-level API, see [`crate::terminal_mode`].
//!
//! # What is raw mode?
//!
//! There are 2 main 'modes' a terminal can be in:
//! - Canonical ('cooked') mode – The default mode
//! - Raw mode – less/no input/output processing is done by the TTY
//!
//! When a terminal program starts, the terminal (should) be in canonical mode.
//! The terminal program can set raw mode for more direct control over I/O but
//! it *should* disable raw mode when it exits. Otherwise, the terminal will be
//! left in raw mode which could break subsequent programs running in the
//! terminal who expect canonical mode.
//!
//! When canonical mode is enabled:
//! - When the user types something, it is echoed back to the user
//!   automatically.
//! - Input is only sent when the user presses enter.
//! - `Ctrl-C` terminates the process and `Ctrl-Z` pauses it.
//! - `Ctrl-S` pauses transmission of data to the terminal until `Ctrl-Q`
//!   is pressed [^1].
//! - When the user enters a carriage return, it gets translated into a
//!   newline.
//! - When you write a newline (`\n`) into stdout, it gets translated into
//!   a CRLF (`\r\n`).
//! - Maybe other minor things depending on the terminal/OS.
//!
//! When raw mode is enabled:
//! - Input is not echoed back to the user.
//! - Input can be read byte-by-byte rather than only being sent when the
//!   user presses enter.
//! - Prevents `Ctrl-C` from terminating the process and `Ctrl-Z` from
//!   suspending it. These are instead sent to the process.
//! - Disables `Ctrl-S` which pauses transmission of data to the terminal
//!   and `Ctrl-Q` which continues transmission of data to the terminal [^1].
//!   These are instead sent to the program running.
//! - Prevents carriage returns from stdin from being translated into
//!   newlines.
//! - Prevents newlines (`\n`) written into stdout from being translated
//!   into a carriage return and a newline (`\r\n`).
//! - Maybe more minor things depending on the terminal/OS.
//!
//! [^1]: <https://viewsourcecode.org/snaptoken/kilo/02.enteringRawMode.html#disable-ctrl-s-and-ctrl-q>
//!
//! # Enabling raw mode
//!
//! You can use [`enable_raw_mode`] to enable raw mode. Its return value
//! disables raw mode on its `Drop` implementation which means if you ignore
//! the return value, it is immediately dropped and raw mode disabled.
//!
//! Here is an example:
//! ```standalone_crate
//! # use std::io;
//! use chromoterm::raw::{enable_raw_mode, raw_mode_enabled};
//!
//! let raw_terminal = enable_raw_mode()?;
//!
//! assert!(raw_mode_enabled()?);
//!
//!
//! // ... do stuff with raw mode enabled
//!
//!
//! // this consumes the `raw_terminal`
//! raw_terminal.disable_raw_mode()?;
//!
//! assert_eq!(raw_mode_enabled()?, false);
//!
//! # Ok::<(), io::Error>(())
//! ```
//!
//! This example shows what you **should not** do when trying to enable raw
//! mode:
//! ```should_panic, standalone_crate
//! # use std::io;
//! use chromoterm::raw::{enable_raw_mode, raw_mode_enabled};
//! 
//! // the return value is discarded and dropped immediately and raw mode disabled
//! enable_raw_mode()?;
//!
//! // panics as raw mode is not enabled
//! assert!(raw_mode_enabled()?);
//!
//! # Ok::<(), io::Error>(())
//! ```

use std::{
	io,
	mem::ManuallyDrop,
	os::fd::{
		BorrowedFd,
		OwnedFd,
		AsFd,
	},
	fs::File,
};

use rustix::{stdio, termios::isatty};

use crate::terminal_mode::{TerminalMode, set_terminal_mode, OptionalActions};

mod error;

pub use error::AccessModeError;

enum TtyFd<'tty> {
	Borrowed(BorrowedFd<'tty>),
	Owned(OwnedFd),
}

impl<'tty> AsFd for TtyFd<'tty> {
	fn as_fd(&self) -> BorrowedFd<'_> {
		match self {
			Self::Borrowed(borrowed_fd) => *borrowed_fd,
			Self::Owned(owned_fd) => owned_fd.as_fd(),
		}
	}
}

impl<'tty> TtyFd<'tty> {
	fn try_get() -> Option<Self> {
		let stdin_fd = stdio::stdin();
		if isatty(stdin_fd) {
			return Some(Self::Borrowed(stdin_fd))
		}
		
		let stdout_fd = stdio::stdout();
		if isatty(stdout_fd) {
			return Some(Self::Borrowed(stdout_fd))
		}
		
		let stderr_fd = stdio::stderr();
		if isatty(stderr_fd) {
			return Some(Self::Borrowed(stderr_fd))
		}
		
		File::open("/dev/tty").ok().map(
			|dev_tty_file| Self::Owned(dev_tty_file.into())
		)
	}
}

/// Object which is returned from `enable_raw_mode`.
///
/// On drop, raw mode will be disabled.
#[must_use = "If you do not use this return value, raw mode may be disabled sooner than you would like."]
pub struct RawTerminal<'tty> {
	original_mode: TerminalMode,
	fd: TtyFd<'tty>,
}

impl<'tty> Drop for RawTerminal<'tty> {
	fn drop(&mut self) {
		let _ = self.disable_raw_mode_inner();
	}
}

impl<'tty> RawTerminal<'tty> {
	/// Disables raw mode early and returns to canonical ('cooked') mode, the
	/// default mode.
	///
	/// You can also just drop the `raw_terminal` but this function provides error
	/// values, which the `Drop` implementation for `RawTerminal` ignores.
	pub fn disable_raw_mode(self) -> io::Result<()> {
		// wrap `raw_terminal` in a `ManuallyDrop` to prevent `raw_terminal`'s
		// destructor from running and disabling raw mode a second time
		let raw_terminal = ManuallyDrop::new(self);

		raw_terminal.disable_raw_mode_inner()
	}

	fn disable_raw_mode_inner(&self) -> io::Result<()> {
		set_terminal_mode(&self.fd, &self.original_mode, Some(OptionalActions::Drain))
	}
}

/// Enables raw mode for the terminal.
///
/// This returns a [`RawTerminal`] struct whose `Drop` implementation disables
/// raw mode.
///
/// # Examples
/// ```standalone_crate
/// # use std::io;
/// # use chromoterm::raw::{enable_raw_mode, raw_mode_enabled};
///
/// // normally, you can assume raw mode to be disabled when the program first starts
/// assert_eq!(raw_mode_enabled()?, false);
///
/// {
/// 	// enable raw mode and create an object which disables raw mode when it is dropped
/// 	let raw_terminal = enable_raw_mode()?;
///     assert!(raw_mode_enabled()?);
///
/// 	// ... do stuff with raw mode enabled
///
///
/// } // `raw_terminal` is dropped, disabling raw mode
///
/// // raw mode is not enabled anymore
/// assert_eq!(raw_mode_enabled()?, false);
///
/// # Ok::<(), io::Error>(())
/// ```
///
/// # What not to do
/// ***Do not discard the returned `RawTerminal`. If you do, it will be dropped
/// immediately and raw mode will be disabled sooner than you would like:***
/// ```should_panic, standalone_crate
/// use chromoterm::raw::{enable_raw_mode, raw_mode_enabled};
/// use chromoterm::terminal_mode::TerminalMode;
///
/// enable_raw_mode()?;
///
/// let mode = TerminalMode::get_mode_of_fd(std::io::stdout());
/// dbg!(mode);
///
/// // PANICS: the object returned by `enable_raw_mode` has already been
/// //         dropped and raw mode disabled.
/// assert_eq!(raw_mode_enabled()?, true);
///
/// # Ok::<(), std::io::Error>(())
/// ```
/// # Errors
/// This function will error on the following conditions:
/// - [`AccessModeError::CouldNotFindTty`] – stdin, stdout, and stderr were all
///   not referring to a terminal, so raw mode could not be set for any of
///   them.
/// - [`AccessModeError::Other(io::Error)`][AccessModeError::Other] – Other
///   error returned by the OS when trying to set raw mode.
#[inline]
pub fn enable_raw_mode<'tty>() -> Result<RawTerminal<'tty>, AccessModeError> {
	Ok(enable_raw_mode_with_fd_inner(
		TtyFd::try_get().ok_or(AccessModeError::CouldNotFindTty)?
	)?)
}

/// Enables raw mode with the given file descriptor.
///
/// ***Do not discard the returned `RawTerminal`. If you do, it will be dropped
/// immediately and raw mode will be disabled sooner than you would like:***
/// 
/// NOTE: The returned `RawTerminal` stores the file descriptor you provide 
/// and keeps it until it is dropped.
#[inline]
pub fn enable_raw_mode_with_fd<'tty>(fd: BorrowedFd<'tty>) -> io::Result<RawTerminal<'tty>> {
	enable_raw_mode_with_fd_inner(TtyFd::Borrowed(fd))
}

fn enable_raw_mode_with_fd_inner<'tty>(fd: TtyFd<'tty>) -> io::Result<RawTerminal<'tty>> {
	let old_mode = TerminalMode::get_mode_of_fd(&fd)?;

	let mut raw_mode = old_mode.clone();
	raw_mode.make_raw();

	set_terminal_mode(&fd, &raw_mode, Some(OptionalActions::Drain))?;

	Ok(RawTerminal {
		original_mode: old_mode,
		fd,
	})
}

/// Attempts to infer whether raw mode is currently enabled.
///
/// This function operates on a best-effort basis as there are minor
/// differences in the properties of raw mode between platforms so it may get
/// things wrong on platforms it has not been tested on.
pub fn raw_mode_enabled() -> Result<bool, AccessModeError> {
	let tty_fd = TtyFd::try_get().ok_or(AccessModeError::CouldNotFindTty)?;

	let current_mode = TerminalMode::get_mode_of_fd(tty_fd)?;

	Ok(current_mode.is_raw())
}