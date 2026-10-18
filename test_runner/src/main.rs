use std::io::{self, BufReader, Read, Write};

use portable_pty::{native_pty_system, PtySize, CommandBuilder};
use anyhow::{Result, anyhow};

fn main() -> Result<()> {

	let mut args = std::env::args_os();
	let _ = args.next().expect("There must be a program path, right?");

	let path = args.next().ok_or(anyhow!("Expected path to executable; got nothing."))?;

	let pty_system = native_pty_system();

	let pair = pty_system.openpty(PtySize {
		rows: 40,
		cols: 80,
		pixel_width: 20,
		pixel_height: 40,
	})?;

	let mut full_path = std::env::current_dir()?;
	full_path.push(path);

	let mut child = pair.slave.spawn_command(
		CommandBuilder::new(full_path)
	)?;

	let mut reader = BufReader::new(pair.master.try_clone_reader()?);

	let mut stdout = io::stdout().lock();

	loop {
		match child.try_wait()? {
			Some(exitcode) => return match exitcode.success() {
				true => Ok(()),
				false => Err(match exitcode.signal() {
					Some(signal) => anyhow!("Executable exitted with exit code {}: {signal}", exitcode.exit_code()),
					None => anyhow!("Exectuable exitted with exit code {}", exitcode.exit_code()),
				})
			},
			None => (),
		}

		// pipe stdout output from the subprocess to the real stdout

		let mut buf: [u8; 256] = [0; 256];
		
		let nread = reader.read(&mut buf)?;
		let read = &buf[0..nread];
		
		stdout.write_all(read)?;
	}
}