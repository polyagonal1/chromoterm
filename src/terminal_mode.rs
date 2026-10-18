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

//! Set terminal attributes and raw mode.
//!
//! Internally, this uses the [termios](c-termios) API provided by the
//! operating system. (Also part of the POSIX spec [here](posix-termios)).
//!
//! # Terminal attributes
//!
//! Assuming a POSIX-like OS, a TTY (terminal) has *attributes*. They could be
//! considered as program-controllable 'settings' if you like. These define how
//! the terminal behaves. There are also different categories of terminal
//! attributes. One category is output modes and defines how standard output
//! (stdout) behaves. One of the attributes (flags) in output modes is `OCRNL`
//! which controls if the terminal maps carriage returns to newlines or not.
//! 
//! There are other categories and many more attributes, but it would be
//! useless listing them all here since this API (currently) does not allow for
//! manually tuning these flags, only checking if the flags consist of raw mode
//! or not.
//!
//! ## Raw mode
//! 
//! Certain combinations of these attributes make a terminal in 'raw mode'. The
//! affects of raw mode is documented in [`crate::raw`]. You can see the exact
//! flags setting raw mode sets and removes [here](cfmakeraw-impl).
//!
//! When you start a program, you can assume that raw mode is disabled and the
//! terminal behaves normally. This means programs which change terminal
//! settings to something other than canonical mode have a responsibility to
//! set terminal mode back to what it was originally. This is enforced in
//! [`crate::raw`] but when using the functions in this module, you have to
//! handle it yourself.
//! 
//! [posix-termios]: <https://pubs.opengroup.org/onlinepubs/9799919799/basedefs/V1_chap11.html#tag_11_02_01>
//! [c-termios]: <https://man7.org/linux/man-pages/man3/termios.3.html>
//! [cfmakeraw-impl]: <https://man7.org/linux/man-pages/man3/termios.3.html#:~:text=Raw%20mode,CS8;>
//!
//! # Getting/setting the currently set terminal attributes
//! To get the terminal attributes that are currently set on a TTY, you can use
//! [`TerminalMode::get_mode_of_fd`].
//! ```standalone_crate
//! use std::io;
//! use chromoterm::terminal_mode::TerminalMode;
//!
//! let current_mode = TerminalMode::get_mode_of_fd(io::stdout())?;
//!
//! println!("{}", current_mode.is_raw());
//!
//! # Ok::<(), io::Error>(())
//! ```
//!
//! To set terminal attributes to something different, you can use the
//! [`set_terminal_mode_of_fd`] function.
//! ```standalone_crate
//! # use std::io;
//! use chromoterm::terminal_mode::{TerminalMode, set_terminal_mode_of_fd};
//!
//! let original_mode = TerminalMode::get_mode_of_fd(io::stdout())?;
//!
//! let mut raw_mode = original_mode.clone();
//! raw_mode.make_raw();
//!
//! set_terminal_mode_of_fd(io::stdout(), &raw_mode)?;
//!
//! let current_mode = TerminalMode::get_mode_of_fd(io::stdout())?;
//! assert!(current_mode.is_raw());
//!
//! set_terminal_mode_of_fd(io::stdout(), &original_mode)?;
//!
//! # Ok::<(), io::Error>(())
//! ```
//!
//! ## Redirection behaviour
//! The TTY can be referred to using the file descriptors of stdin, stdout,
//! or stderr normally. Assuming none of them have been redirected, then
//! they should all point to same TTY device and getting/setting attributes
//! with stdin, has the same affect on stdout and stderr.
//!
//! If however, stdout *was* redirected to something else, attempting to
//! get/set terminal mode on stdout would fail with the OS error code of
//! `ENOTTY` (the fd was not a TTY).
//!
//! If all the stdio file descriptors (stdin, stdout, and stderr) are all
//! redirected, you can also open the `/dev/tty` file and use its fd.
//! `/dev/tty` directly refers to the controlling terminal of the current
//! process.

use std::{
	io,
	os::fd::AsFd,
};

use rustix::{
	io::retry_on_intr,
	termios::{
		InputModes, LocalModes,
		OptionalActions, OutputModes,
		Termios, tcgetattr, tcsetattr,
	},
};

/// Terminal attributes. See [the module documentation][`self`] for more info.
#[derive(Debug, Clone)]
pub struct TerminalMode {
	termios: Termios,
}

impl TerminalMode {
	/// Gets the terminal attributes of the TTY that the specified file
	/// descriptor refers to.
	///
	/// If the file descriptor provided (stdout for example), has been
	/// redircted to something else like a file, this fails with the os error
	/// code of `ENOTTY`.
	pub fn get_mode_of_fd<Fd: AsFd>(tty_fd: Fd) -> io::Result<Self> {
		let fd = tty_fd.as_fd();
		
		Ok(Self {
			termios: retry_on_intr(|| tcgetattr(fd))?,
		})
	}
	
	/// Makes `Self` represent raw mode.
	pub fn make_raw(&mut self) {
		self.termios.make_raw()
	}
	
	/// Tries to infer whether `self` has raw mode enabled
	pub fn is_raw(&self) -> bool {
		// Flags set by cfmakeraw:
		// https://man7.org/linux/man-pages/man3/termios.3.html#:~:text=Raw%20mode,CS8;
		
		if self.termios.input_modes.intersects(
			InputModes::PARMRK
			| InputModes::ISTRIP
			| InputModes::INLCR
			| InputModes::IGNCR
			| InputModes::ICRNL
			| InputModes::IXON
		) {
			return false
		}
		
		if self.termios.output_modes.intersects(
			OutputModes::OPOST
		) {
			return false
		}
		
		if self.termios.local_modes.intersects(
			LocalModes::ECHO
			| LocalModes::ECHONL
			| LocalModes::ICANON
			| LocalModes::ISIG
			| LocalModes::IEXTEN
		) {
			return false
		}
		
		true
	}
}

/// Sets the terminal attributes of the TTY refered to by `fd` to `mode`.
pub fn set_terminal_mode_of_fd<Fd: AsFd>(fd: Fd, mode: &TerminalMode) -> io::Result<()> {
	let fd = fd.as_fd();
	Ok(retry_on_intr(
		|| tcsetattr(fd, OptionalActions::Now, &mode.termios)
	)?)
}