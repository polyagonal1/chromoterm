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
//! The terminal (TTY) has configuration flags that can be set by programs.
//! The OS-defined API for it defines a `termios` structure, which is the type
//! representing these configuration flags. The fields of which are as follows:
//! - `c_iflag` (input modes)
//! todo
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
//! [`set_terminal_mode`] function.
//! ```standalone_crate
//! # use std::io;
//! use chromoterm::terminal_mode::{TerminalMode, set_terminal_mode};
//!
//! let original_mode = TerminalMode::get_mode_of_fd(io::stdout())?;
//!
//! let mut raw_mode = original_mode.clone();
//! raw_mode.make_raw();
//!
//! set_terminal_mode(io::stdout(), &raw_mode, None)?;
//!
//! let current_mode = TerminalMode::get_mode_of_fd(io::stdout())?;
//! assert!(current_mode.is_raw());
//!
//! set_terminal_mode(io::stdout(), &original_mode, None)?;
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
	fmt,
	cell::{RefCell, Ref, RefMut},
	os::fd::AsFd,
};

use rustix::{
	io::retry_on_intr,
	termios::{
		Termios,
		tcgetattr, tcsetattr,
	},
};

use types::{HasInner, IntoInner, FromInner, AsInner};

mod types;

pub use types::{
	OptionalActions,
	InputModes, OutputModes, ControlModes, LocalModes,
	SpecialCodes, SpecialCodeIndex,
	speed
};

/// Terminal attributes.
///
/// See [the module documentation][`super`] for more info.
#[derive(Clone)]
pub struct TerminalMode {
	pub(super) termios: RefCell<Termios>,
	pub input_modes: InputModes,
	pub output_modes: OutputModes,
	pub local_modes: LocalModes,
	pub control_modes: ControlModes,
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

	/// Tries to infer whether `self` has raw mode enabled.
	pub fn is_raw(&self) -> bool {
		// Flags set by cfmakeraw:
		// https://man7.org/linux/man-pages/man3/termios.3.html#:~:text=Raw%20mode,CS8;

		if self.input_modes.intersects(
			InputModes::PARMRK
				| InputModes::ISTRIP
				| InputModes::INLCR
				| InputModes::IGNCR
				| InputModes::ICRNL
				| InputModes::IXON
		) {
			return false
		}

		if self.output_modes.intersects(
			OutputModes::OPOST
		) {
			return false
		}

		if self.local_modes.intersects(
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

impl TerminalMode {
	/// Gets the terminal attributes of the TTY that the specified file
	/// descriptor refers to.
	///
	/// If the file descriptor provided (stdout for example), has been
	/// redircted to something else like a file, this fails with the os error
	/// code of `ENOTTY`.
	#[inline]
	pub fn get_mode_of_fd<Fd: AsFd>(fd: Fd) -> io::Result<Self> {
		let fd = fd.as_fd();
		Ok(Self::from_inner(
			retry_on_intr(|| tcgetattr(fd))?
		))
	}
}

/// Sets the terminal attributes of the TTY refered to by `fd` to `mode`.
#[inline]
pub fn set_terminal_mode<Fd: AsFd>(
	fd: Fd,
	mode: &TerminalMode,
	optional_actions: Option<OptionalActions>
) -> io::Result<()> {
	
	let fd = fd.as_fd();
	
	// no other borrows to `mode.termios` can be made during the existence of this variable
	let mut termios_mut_ref = mode.termios.borrow_mut();
	
	TerminalMode::update_inner(mode, &mut termios_mut_ref);
	
	Ok(retry_on_intr(
		|| tcsetattr(
			fd,
			optional_actions.map_or(
				rustix::termios::OptionalActions::Now,
				|oa| match oa {
					OptionalActions::Drain => rustix::termios::OptionalActions::Drain,
					OptionalActions::Flush => rustix::termios::OptionalActions::Flush,
				}
			),
			&termios_mut_ref
		)
	)?)
}
