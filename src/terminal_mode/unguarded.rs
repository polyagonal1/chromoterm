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

/// Sets the terminal attributes of the TTY refered to by `fd` to `mode`.
pub fn set_terminal_mode_with_fd_unguarded<Fd: AsFd>(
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

#[inline]
pub fn set_terminal_mode_unguarded(
	mode: &TerminalMode,
	optional_actions: Option<OptionalActions>,
) -> io::Result<()> {
	
	let fd = get_tty_fd()?;
	
	set_terminal_mode_with_fd_unguarded(fd, mode, optional_actions)
}