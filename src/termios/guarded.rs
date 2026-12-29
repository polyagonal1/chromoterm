use std::{
	io,
	os::fd::AsFd,
};

use super::{
	filedesc::{TtyFd, get_tty_fd},
	TerminalMode,
	OptionalActions,
};

/// Guard returned by [`TerminalMode::set_as_current_with_fd`] which resets the
/// termios state back to what it was before it was modified.
///
/// This struct stores the original termios state, a file descriptor referring
/// to the TTY, and the [`OptionalActions`] that should be used when resetting
/// termios state, if any.
#[must_use = "The guard will be immediately dropped and the termios state reset! This will do nothing."]
pub struct ModeGuardWithFd<Fd: AsFd> {
	fd: Fd,
	original_mode: TerminalMode,
	optional_actions: Option<OptionalActions>,
}

impl<Fd: AsFd> Drop for ModeGuardWithFd<Fd> {
	#[inline]
	fn drop(&mut self) {
		let _ = self.reset_terminal_mode_inner();
	}
}

impl<Fd: AsFd> ModeGuardWithFd<Fd> {
	/// Sets the [`OptionalActions`] that should be used when resetting termios
	/// state.
	#[inline]
	pub fn set_optional_actions(&mut self, optional_actions: Option<OptionalActions>) {
		self.optional_actions = optional_actions
	}

	/// Consumes `self`, and resets termios state, providing error information
	/// if any occur.
	#[inline]
	pub fn reset_terminal_mode(self) -> io::Result<()> {
		self.reset_terminal_mode_inner()
	}

	#[inline]
	fn reset_terminal_mode_inner(&self) -> io::Result<()> {
		self.original_mode.set_as_current_unguarded_with_fd(&self.fd, self.optional_actions)
	}
}

/// Guard returned by [`TerminalMode::set_as_current`] which resets the termios
/// state back to what it was before it was modified.
///
/// This struct stores the original termios state, a file descriptor referring
/// to the TTY, and the [`OptionalActions`] that should be used when resetting
/// termios state, if any.
pub type ModeGuard<'a> = ModeGuardWithFd<TtyFd<'a>>;

impl TerminalMode {
	/// Sets the terminal mode, returning a guard that, on `Drop`, sets the 
	/// terminal mode back to what it was before the change was made.
	///
	/// Note that the file descriptor passed in is stored inside the returned
	/// [`ModeGuard<'a>`][ModeGuard] and must stay open for it's lifetime.
	#[inline]
	pub fn set_as_current_with_fd<Fd: AsFd>(
		&self,
		fd: Fd,
		optional_actions: Option<OptionalActions>,
	) -> io::Result<ModeGuardWithFd<Fd>> {

		let original_mode = TerminalMode::get_current_with_fd(&fd)?;

		self.set_as_current_unguarded_with_fd(&fd, optional_actions)?;

		Ok(ModeGuardWithFd {
			fd,
			original_mode,
			optional_actions,
		})
	}

	/// Finds the fd of the terminal, and sets the termios state, returning a 
	/// guard that, on `Drop`, sets the terminal mode back to what it was 
	/// before termios state was modified. 
	#[inline]
	pub fn set_as_current<'a>(
		&self,
		optional_actions: Option<OptionalActions>,
	) -> io::Result<ModeGuard<'a>> {
		let fd = get_tty_fd()?;
		let original_mode = TerminalMode::get_current_with_fd(&fd)?;

		self.set_as_current_unguarded_with_fd(&fd, optional_actions)?;

		Ok(ModeGuard {
			fd,
			original_mode,
			optional_actions: None,
		})
	}
}