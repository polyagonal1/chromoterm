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

//! Raw mode and other terminal attributes. 
//! 
//! # What is a termios state?
//!
//! Every terminal (TTY) session has a termios state. This state defines the
//! exact way input/output should be handled by the terminal as well as how
//! data is transmitted between the computer and the terminal (which is only
//! relavant if you use a physical terminal instead of a terminal emulator).
//! You could think of the word 'termios' as an abbreviation of 'TERMinal
//! Input/Output System', but that may not be "official".
//!
//! The termios state can be set by programs to use to their advantage. For
//! example, if you set the attributes in a certain way, you can get user input
//! byte-by-byte instead of having to wait until the user presses enter. Most
//! full-screen terminal applications (eg text editors) utilise the termios
//! state in some way.
//!
//! This state is represented by the OS-provided struct `termios` and is
//! defined in the
//! [termios.h](https://pubs.opengroup.org/onlinepubs/7908799/xsh/termios.h.html)
//! header file on most platforms. This structure has (but is not limited to)
//! the following fields:
//! - `c_iflag` – Input Modes; has type `tcflag_t`
//! - `c_oflag` – Output Modes; has type `tcflag_t`
//! - `c_cflag` – Control Modes; has type `tcflag_t`
//! - `c_lflag` – Local Modes; has type `tcflag_t`
//! - `cc_c` – Control Characters; is an array of `cc_t`'s with length `NCCS`
//!
//! `tcflag_t` is a type definition that is equivalent to an unsigned integer. 
//! The actual type used differs across platforms, but is usually a C `uint`. 
//! It is used like a bitflags type where each bit in the `tcflag_t` type 
//! corresponds to a different setting that can be set or unset depending on 
//! the `termios` field that it is representing. The header file defines 
//! constants of type `tcflag_t` for each flag (setting) for each of the 
//! `c_iflag`, `c_oflag`, `c_cflag`, `c_lflag` fields.
//!
//! Each index of the `cc_c` array represents an action that the TTY line
//! discipline can do, like erase a character (`ERASE`), erase a word
//! (`WERASE`), suspend the process (`SUSP`), kill the process (`INTR`), and
//! others. The value of each item in the array is a `cc_t` which is the same
//! as a `u8` and it represents the byte that TTY line discipline should look
//! for to trigger the action. `NCCS` is an unsigned integer which controls the
//! length of the array.
//! 
//! The `termios` structure is represented by this crate as [`TerminalMode`].
//! It has the following signature:
//! ```no_run
//! # use chromoterm::termios::*;
//! pub struct TerminalMode {
//! 	input_modes: InputModes, // corresponds to `c_iflag`
//! 	output_modes: OutputModes, // corresponds to `c_oflag`
//! 	control_modes: ControlModes, // corresponds to `c_cflag`
//! 	local_modes: LocalModes, // corresponds to `c_lflag`
//! 	special_codes: SpecialCodes, // corresponds to `c_cc`
//! 	/* private fields */
//! }
//! ```
//! 
//! [`InputModes`], [`OutputModes`], [`ControlModes`], and [`LocalModes`] are
//! all bitflags-like types with associated constants defining all the settings
//! that can be set or unset. They are essentially wrappers around `tcflag_t`
//! with Rust idioms.
//!
//! [`SpecialCodes`] is an array indexable by [`SpecialCodeIndex`]. There are
//! associated constants defined on `SpecialCodeIndex` which represent all the
//! different special functions that are triggered by a specific character
//! coming into standard input.
//!
//! ## Raw mode
//!
//! Raw mode (sometimes called non-canonical mode) is just a specific type of
//! configuration of the `termios` struct that make the terminal behave in a
//! way where:
//! - Input is available byte-by-byte and you do not need to wait for the user
//!   to press enter.
//! - Character echoing is disabled (what the user types does not automatically
//!   get displayed on the terminal window).
//! - Output post-processing like mapping newlines to CRNL, mapping carriage
//!   returns to newlines; and any input pre-processing is all
//!   disabled.
//! - `Ctrl-C`, `Ctrl-Z`, and other common shortcuts do not do what they
//!   normally do and are instead sent to the process.
//!
//! You can use [`TerminalMode::make_raw`] to modify the flags values in a way
//! so that they represent raw mode. If this new value is then set as the new
//! termios state, you would say raw mode has been enabled. 
//! 
//! [`TerminalMode::is_raw`] is also provided to try to infer whether raw mode 
//! is enabled based on certain flags being set or unset. It has not had 
//! extensive testing and may not work every time on all platforms.
//!
//! ## Further reading
//!
//! - The TTY Demystified: <https://www.linusakesson.net/programming/tty/>
//! - POSIX specification: <https://pubs.opengroup.org/onlinepubs/7908799/xbd/termios.html#tag_008_002>
//! - Linux man pages: <https://man7.org/linux/man-pages/man3/termios.3.html>
//! - FreeBSD man pages: <https://man.freebsd.org/cgi/man.cgi?query=termios>
//!
//! # Get termios state
//! The [`TerminalMode::get_current`] function finds the the file descriptor of
//! the terminal (usually stdin, stdout, or stderr), and returns the terminal's
//! current termios state.
//! ```
//! # use std::io;
//! use chromoterm::termios::TerminalMode;
//!
//! let termios_state = TerminalMode::get_current()?;
//!
//! println!("The current termios state is {termios_state:#?}");
//! #
//! # io::Result::Ok(())
//! ```
//! This should output something similar to:
//! ```text
//! The current termios state is TerminalMode {
//!     output_modes: OutputModes(
//!         OPOST | ONLCR,
//!     ),
//!     input_modes: InputModes(
//!         BRKINT | ICRNL | IXON | IXANY | IMAXBEL,
//!     ),
//!     local_modes: LocalModes(
//!         ECHOCTL | ECHOKE | ISIG | ICANON | ECHO | ECHOE | IEXTEN,
//!     ),
//!     control_modes: ControlModes(
//!         CSIZE | CREAD | HUPCL,
//!     ),
//!     special_codes: SpecialCodes { VEOF: ^D, VEOL: M-^?, VEOL2: M-^?, VERASE: ^?, VWERASE: ^W, VKILL: ^U, VREPRINT: ^R, unknown: M-^?, VINTR: ^C, VQUIT: ^\, VSUSP: ^Z, VDSUSP: ^Y, VSTART: ^Q, VSTOP: ^S, VLNEXT: ^V, VDISCARD: ^O, VMIN: ^A, VTIME: <undef>, VSTATUS: ^T, unknown: M-^? },
//!     input_speed: 9600,
//!     output_speed: 9600,
//! }
//! ```
//!
//! Alternatively, if you want to provide it with your own file descriptor, you
//! can use [`TerminalMode::get_current_with_fd`].
//! ```
//! use std::io::{self, Write};
//! use chromoterm::termios::TerminalMode;
//!
//! let stdout = io::stdout();
//! let mut lock = stdout.lock();
//!
//! let termios_state = TerminalMode::get_current_with_fd(stdout)?;
//!
//! writeln!(lock, "The current termios state is {termios_state:#?}")?;
//! #
//! # io::Result::Ok(())
//! ```
//!
//! # Set termios state
//! This module provides four variants of the function used to get terminal
//! mode. Here are all of them along with their properties:
//! |                                  | Returns a guard                          | Doesn't return a guard                             |
//! | -------------------------------- | ---------------------------------------- | -------------------------------------------------- |
//! | Sets state on the fd it finds    | [`TerminalMode::set_as_current`]         | [`TerminalMode::set_as_current_unguarded`]         |
//! | Sets state on the fd you provide | [`TerminalMode::set_as_current_with_fd`] | [`TerminalMode::set_as_current_unguarded_with_fd`] |
//!
//! You can assume that, when a program first starts, [raw mode](self#raw-mode)
//! is disabled: input comes to your program when the user presses enter;
//! newlines are mapped to CRNL; `Ctrl-C` stops the program, `Ctrl-Z` suspends
//! it; etc. It is the program's responsibility to make sure that, when it
//! finishes, termios state is the same as it was when the program started.
//! This is something that the guard returned by `set_terminal_mode` and
//! `set_terminal_mode_with_fd` can help with, as when the guard is dropped,
//! the termios state is set to what it was before the termios state was
//! modified.
//!
//! The guard type also provides the [`ModeGuard::reset_terminal_mode`]
//! method which is the same as just dropping the guard, but it provides error
//! information which would be ignored otherwise.
//!
//! ## Examples
//!
//! Setting raw mode:
//! ```
//! # use std::io;
//! use chromoterm::termios::TerminalMode;
//!
//! let original_mode = TerminalMode::get_current()?;
//! assert!(!original_mode.is_raw());
//!
//! let mut raw_mode = original_mode.clone();
//! raw_mode.make_raw();
//! assert!(raw_mode.is_raw());
//!
//! let mode_guard = raw_mode.set_as_current(None)?;
//! let new_mode = TerminalMode::get_current()?;
//! assert!(new_mode.is_raw());
//!
//! // ... do stuff here
//!
//! mode_guard.reset_terminal_mode()?;
//!
//! let mode = TerminalMode::get_current()?;
//! assert!(!mode.is_raw());
//! #
//! # io::Result::Ok(())
//! ```
//!
//! ```
//! use std::io;
//! use chromoterm::termios::{TerminalMode, LocalModes};
//!
//! let stdin = io::stdin();
//! let mut lock = stdin.lock();
//!
//! let current_mode: TerminalMode = TerminalMode::get_current_with_fd(&stdin)?;
//!
//! {
//! 	let mut new_mode = current_mode.clone();
//!
//! 	new_mode.local_modes &=
//! 		!LocalModes::ICANON & // allow input to be read byte-by-byte
//! 		!LocalModes::IEXTEN & // remove any extra input processing that may occur
//! 		!LocalModes::ECHO; // disable character echoing
//!
//! 	let _guard = new_mode.set_as_current_with_fd(&stdin, None)?;
//!
//! 	// ...
//!
//! } // `guard` is dropped and the original termios state is restored
//! #
//! # io::Result::Ok(())
//! ```


use std::{
	io, fmt,
	os::fd::AsFd,
	cell::{RefCell, Ref, RefMut},
};

use rustix::{
	io::retry_on_intr,
	termios::{tcgetattr, Termios},
};

use types::{HasInner, IntoInner, FromInner, AsInner};
use filedesc::get_tty_fd;

mod types;
mod filedesc;

mod unguarded;
mod guarded;

pub use types::{
	OptionalActions,
	InputModes, OutputModes, ControlModes, LocalModes,
	SpecialCodes, SpecialCodeIndex,
	speed
};
pub use guarded::{
	ModeGuardWithFd,

	ModeGuard,
};

/// Terminal attributes.
///
/// Note that the effect of flags not strongly governed by POSIX, like 
/// [`LocalModes::IEXTEN`], have different effects on different platforms and 
/// the relavant documentation should be consulted:
/// - POSIX: <https://pubs.opengroup.org/onlinepubs/9799919799/basedefs/V1_chap11.html>
/// - Linux: <https://man7.org/linux/man-pages/man3/termios.3.html>
/// - FreeBSD: <https://man.freebsd.org/cgi/man.cgi?query=termios>
///
/// # The search for terminals
///
/// For associated functions that access the current termios state that do not 
/// need a file descriptor as one of their inputs (like [`Self::get_current`]), 
/// it will find a suitable file descriptor to use as follows:  
/// - It will first check if if any of the stdin, stdout, or stderr fd's refer 
///   to real TTYs in that order, and will use the first one it finds that is a 
///   TTY.
/// - If none of the stdio fds refer to TTYs, it will open the `/dev/tty` file 
///   (which is a reference to the controlling terminal for programs with one), 
///   and if it succeeds, will use it's file descriptor to perform the 
///   termios-related operation.
///
/// # Optional actions
/// The `optional_actions` argument of the associated functions that set 
/// termios state specify optional things to do before they actually modify 
/// termios state.
/// - `None` – Set the termios state immediately (`TCSANOW`).
/// - <code>Some([`OptionalActions`])</code> – Does the action specified by 
///   the [`OptionalActions`] before setting termios state. See its 
///   documentation for more info. 
///
/// For guarded ones, you can set the optional actions used by the guard with 
/// their [`set_optional_actions`][super::ModeGuardWithFd::set_optional_actions] 
/// method.
#[derive(Clone)]
pub struct TerminalMode {
	pub(super) termios: RefCell<Termios>,

	/// Flags controlling how input from the user is processed before it is
	/// read by programs.
	pub input_modes: InputModes,

	/// Flags controlling how output written into stdout is processed before it 
	/// is displayed.
	pub output_modes: OutputModes,

	/// Flags controlling high level modes not specific to either of stdin or 
	/// stdout, like character echoing and how signals are handled.
	pub local_modes: LocalModes,

	/// Flags controlling the low level details of how data is transferred 
	/// between the computer and the terminal.
	pub control_modes: ControlModes,

	/// An array indexable by [`SpecialCodeIndex`][super::SpecialCodeIndex] 
	/// where the index represents the special action (like deleting 
	/// characters and words, suspending and killing the process, etc); and the 
	/// value represents the byte to look for to do that action.
	pub special_codes: SpecialCodes,
}

impl HasInner for TerminalMode {
	type Inner = Termios;
}

impl FromInner for TerminalMode {
	#[inline]
	fn from_inner(termios: Termios) -> Self {
		TerminalMode {
			termios: RefCell::new(termios.clone()),
			input_modes: InputModes::from_inner(termios.input_modes),
			output_modes: OutputModes::from_inner(termios.output_modes),
			local_modes: LocalModes::from_inner(termios.local_modes),
			control_modes: ControlModes::from_inner(termios.control_modes),
			special_codes: SpecialCodes::from_inner(termios.special_codes),
		}
	}
}

impl IntoInner for TerminalMode {
	/// Returns the inner `Termios` struct as-is, without pre-updating them to 
	/// match the user-facing fields.
	#[inline]
	fn into_inner(self) -> Self::Inner {
		self.termios.into_inner()
	}
}

impl fmt::Debug for TerminalMode {
	fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
		f.debug_struct("TerminalMode")
			.field("output_modes", &self.output_modes)
			.field("input_modes", &self.input_modes)
			.field("local_modes", &self.local_modes)
			.field("control_modes", &self.control_modes)
			.field("special_codes", &self.special_codes)
			.field("input_speed", &self.termios.borrow().input_speed())
			.field("output_speed", &self.termios.borrow().output_speed())
			.finish()
	}
}

impl TerminalMode {
	/// Changes the fields of `termios_mut_ref` to the values of the
	/// user-facing fields.
	#[inline]
	pub(super) fn update_inner(&self, termios_mut_ref: &mut RefMut<Termios>) {
		termios_mut_ref.output_modes = *self.output_modes.as_inner();
		termios_mut_ref.input_modes = *self.input_modes.as_inner();
		termios_mut_ref.local_modes = *self.local_modes.as_inner();
		termios_mut_ref.control_modes = *self.control_modes.as_inner();
		termios_mut_ref.special_codes.clone_from(self.special_codes.as_inner());
	}

	/// Changes the user-facing fields of the struct to the ones in the inner
	/// termios struct.
	///
	/// This function takes an immutable borrow of `self.termios` which means
	/// ***no mutable borrows to `self.termios` must exist when calling this
	/// function otherwise it panics.***
	#[inline]
	pub(super) fn update_fields(&mut self) {
		let termios_ref: Ref<Termios> = self.termios.borrow();

		self.output_modes = OutputModes::from_inner(termios_ref.output_modes);
		self.input_modes = InputModes::from_inner(termios_ref.input_modes);
		self.local_modes = LocalModes::from_inner(termios_ref.local_modes);
		self.control_modes = ControlModes::from_inner(termios_ref.control_modes);
		self.special_codes = SpecialCodes::from_inner(termios_ref.special_codes.clone());
	}

	/// Makes `Self` represent raw mode.
	pub fn make_raw(&mut self) {
		// no other borrows to `self.termios` can be made while this borrow exists
		let mut termios_mut_ref: RefMut<Termios> = self.termios.borrow_mut();

		// Make sure the inner Termios struct is up-to-date with any changes
		// the user may have made to the public fields, reusing the same
		// mutable borrow to `self.termios`.
		TerminalMode::update_inner(&*self, &mut termios_mut_ref);

		termios_mut_ref.make_raw();

		// `self.update_fields` takes an immutable reference to `self.termios`
		// so `termios_mut_ref` must be dropped before `update_fields` is called.
		drop(termios_mut_ref);

		self.update_fields();
	}

	/// Tries to infer whether `self` has raw mode enabled based on the flags 
	/// set in `self`.
	pub fn is_raw(&self) -> bool {
		// Flags set by cfmakeraw:
		// https://man7.org/linux/man-pages/man3/termios.3.html#:~:text=Raw%20mode,CS8;

		if !self.input_modes.intersects(
			InputModes::PARMRK
				| InputModes::ISTRIP
				| InputModes::INLCR
				| InputModes::IGNCR
				| InputModes::ICRNL
				| InputModes::IXON
		) {
			return true
		}

		if !self.output_modes.intersects(
			OutputModes::OPOST
		) {
			return true
		}

		if !self.local_modes.intersects(
			LocalModes::ECHO
				| LocalModes::ECHONL
				| LocalModes::ICANON
				| LocalModes::ISIG
				| LocalModes::IEXTEN
		) {
			return true
		}

		false
	}
}

impl TerminalMode {
	/// Returns the input baud rate.
	#[inline]
	pub fn input_speed(&self) -> u32 {
		let termios_ref = self.termios.borrow();

		termios_ref.input_speed()
	}

	/// Returns the output baud rate.
	#[inline]
	pub fn output_speed(&self) -> u32 {
		let termios_ref = self.termios.borrow();

		termios_ref.output_speed()
	}

	/// Sets the input and output baud rate.
	#[inline]
	pub fn set_speed(&mut self, new_speed: u32) -> io::Result<()> {
		let mut termios_mut_ref: RefMut<Termios> = self.termios.borrow_mut();

		Ok(
			termios_mut_ref.set_speed(new_speed)?
		)
	}

	/// Sets the input baud rate.
	#[inline]
	pub fn set_input_speed(&mut self, new_speed: u32) -> io::Result<()> {
		let mut termios_mut_ref: RefMut<Termios> = self.termios.borrow_mut();

		Ok(
			termios_mut_ref.set_input_speed(new_speed)?
		)
	}

	/// Sets the output baud rate.
	#[inline]
	pub fn set_output_speed(&mut self, new_speed: u32) -> io::Result<()> {
		let mut termios_mut_ref: RefMut<Termios> = self.termios.borrow_mut();

		Ok(
			termios_mut_ref.set_output_speed(new_speed)?
		)
	}
}

impl TerminalMode {
	/// Gets the current termios state of the terminal.
	///
	/// # Errors
	///
	/// This function fails with `io::ErrorKind::Uncategorized` (OS error code
	/// `ENOTTY`) when the caller is not running inside a terminal, and there
	/// is therefore, no current termios state.
	#[inline]
	pub fn get_current() -> io::Result<TerminalMode> {
		let fd = get_tty_fd()?;

		TerminalMode::get_current_with_fd(fd)
	}

	/// Gets the terminal attributes of the TTY that the specified file
	/// descriptor refers to.
	///
	/// # Errors
	///
	/// If the file descriptor provided (stdout for example), has been
	/// redircted to something that is not a TTY like a file, this fails with
	/// the OS error code of `ENOTTY`, which maps to
	/// `io::ErrorKind::Uncategorized`.
	#[inline]
	pub fn get_current_with_fd<Fd: AsFd>(fd: Fd) -> io::Result<TerminalMode> {
		let fd = fd.as_fd();

		Ok(Self::from_inner(
			retry_on_intr(|| tcgetattr(fd))?
		))
	}
}
