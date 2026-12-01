use std::{
	io,
	os::fd::AsFd,
};

use rustix::{
	io::retry_on_intr,
	termios::tcsetattr,
};

use super::{
	TerminalMode, OptionalActions,
	filedesc::get_tty_fd,
};

impl TerminalMode {
	/// Sets the terminal attributes of the TTY refered to by `fd` to `mode`.
	/// 
	/// It is the caller's responsibility to make sure termios state gets reset 
	/// back to what it was before calling this method.
	pub fn set_as_current_unguarded_with_fd<Fd: AsFd>(
		&self,
		fd: Fd,
		optional_actions: Option<OptionalActions>
	) -> io::Result<()> {
		
		let fd = fd.as_fd();

		// no other borrows to `self.termios` can be made during the existence of this variable
		let mut termios_mut_ref = self.termios.borrow_mut();

		TerminalMode::update_inner(self, &mut termios_mut_ref);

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
	
	/// Find the fd of the TTY, and set the termios state of the terminal 
	/// referred to by that fd to `self`.
	#[inline]
	pub fn set_as_current_unguarded(
		&self,
		optional_actions: Option<OptionalActions>,
	) -> io::Result<()> {
		let fd = get_tty_fd()?;

		self.set_as_current_unguarded_with_fd(fd, optional_actions)
	}
}