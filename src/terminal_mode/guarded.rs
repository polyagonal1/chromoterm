use std::{
	io,
	os::fd::AsFd,
};

use super::{
	filedesc::{TtyFd, get_tty_fd},
	TerminalMode,
	OptionalActions,
	get_terminal_mode_with_fd,
	
	set_terminal_mode_with_fd_unguarded,
	set_terminal_mode_unguarded,
};

pub struct ModeGuardWithFd<Fd: AsFd> {
	fd: Fd,
	original_mode: TerminalMode,
	optional_actions: Option<OptionalActions>,
}

impl<Fd: AsFd> Drop for ModeGuardWithFd<Fd> {
	fn drop(&mut self) {
		let _ = self.reset_terminal_mode_inner();
	}
}

impl<Fd: AsFd> ModeGuardWithFd<Fd> {
	#[inline]
	pub fn set_optional_actions(&mut self, optional_actions: Option<OptionalActions>) {
		self.optional_actions = optional_actions
	}

	#[inline]
	pub fn reset_terminal_mode(self) -> io::Result<()> {
		self.reset_terminal_mode_inner()
	}

	#[inline]
	fn reset_terminal_mode_inner(&self) -> io::Result<()> {
		set_terminal_mode_with_fd_unguarded(&self.fd, &self.original_mode, self.optional_actions)
	}
}



/// Sets the terminal mode, returning a guard that sets the terminal mode back
/// to what it was before the change was made on Drop. 
///
/// Note that the file descriptor passed in is stored inside the returned 
/// [`ModeGuard<'a>`][ModeGuard] and must stay open for it's lifetime.
#[inline]
pub fn set_terminal_mode_with_fd<Fd: AsFd>(
	fd: Fd,
	new_mode: &TerminalMode,
	optional_actions: Option<OptionalActions>,
) -> io::Result<ModeGuardWithFd<Fd>> {
	
	let original_mode = get_terminal_mode_with_fd(&fd)?;
	
	set_terminal_mode_with_fd_unguarded(&fd, new_mode, optional_actions)?;
	
	Ok(ModeGuardWithFd {
		fd,
		original_mode,
		optional_actions,
	})
}

pub struct ModeGuard<'a> {
	inner: ModeGuardWithFd<TtyFd<'a>>,
}

impl<'a> Drop for ModeGuard<'a> {
	fn drop(&mut self) {
		let _ = self.inner.reset_terminal_mode_inner();
	}
}

impl<'a> ModeGuard<'a> {
	#[inline]
	pub fn set_optional_actions(&mut self, optional_actions: Option<OptionalActions>) {
		self.inner.set_optional_actions(optional_actions)
	}

	#[inline]
	pub fn reset_terminal_mode(self) -> io::Result<()> {
		self.inner.reset_terminal_mode_inner()
	}
}

#[inline]
pub fn set_terminal_mode<'a>(
	new_mode: &TerminalMode,
	optional_actions: Option<OptionalActions>,
) -> io::Result<ModeGuard<'a>> {
	
	let fd = get_tty_fd()?;
	let original_mode = get_terminal_mode_with_fd(&fd)?;
	
	set_terminal_mode_with_fd_unguarded(&fd, &new_mode, optional_actions)?;
	
	Ok(ModeGuard {
		inner: ModeGuardWithFd {
			fd,
			original_mode,
			optional_actions: None,
		}
	})
}