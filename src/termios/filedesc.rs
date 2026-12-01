use std::{
	io, fs,
	os::fd::{BorrowedFd, OwnedFd, AsFd}
};

use rustix::{
	stdio,
	termios::isatty,
};

/// A file descriptor refering to the TTY. 
/// 
/// This can be a file descriptor managed by the user, any of the stdio fd's, 
/// or an owned file descriptor referring to `/dev/tty`.
pub enum TtyFd<'a> {
	/// Any of the stdio fd's or a file descriptor managed by the user
	Borrowed(BorrowedFd<'a>),
	
	/// An owned file descriptor that refers to a TTY. This will almost always 
	/// be `/dev/tty`.
	Owned(OwnedFd),
}

impl<'a> AsFd for TtyFd<'a> {
	#[inline]
	fn as_fd(&self) -> BorrowedFd<'_> {
		match self {
			Self::Borrowed(borrowed_fd) => *borrowed_fd,
			Self::Owned(owned_fd) => owned_fd.as_fd(),
		}
	}
}

pub fn get_tty_fd() -> io::Result<TtyFd<'static>> {
	// note that the order that the stdio fds are checked is documented in terminal_mode_struct.rs
	
	let stdin = stdio::stdin();
	if isatty(stdin) {
		return Ok(TtyFd::Borrowed(stdin))
	}
	
	let stdout = stdio::stdout();
	if isatty(stdout) {
		return Ok(TtyFd::Borrowed(stdout))
	}
	
	let stderr = stdio::stderr();
	if isatty(stderr) {
		return Ok(TtyFd::Borrowed(stderr))
	}
	
	let dev_tty_file = fs::File::open("/dev/tty")?;
	
	debug_assert!(isatty(dev_tty_file.as_fd()));
	
	Ok(TtyFd::Owned(dev_tty_file.into()))
}
