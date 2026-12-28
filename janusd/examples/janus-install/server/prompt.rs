// SPDX-License-Identifier: GPL-3.0-or-later
use super::Result;
use nix::sys::termios::{LocalFlags, SetArg::TCSAFLUSH, tcgetattr, tcsetattr};
use std::io::{self, IsTerminal, Write};

fn read() -> Result<String> {
	let input = io::stdin();
	let saved = tcgetattr(&input)?;
	let mut hidden = saved.clone();
	hidden
		.local_flags
		.remove(LocalFlags::ECHO | LocalFlags::ECHONL | LocalFlags::ISIG);
	let mut line = String::new();
	let mut prompt = io::stderr().lock();
	tcsetattr(&input, TCSAFLUSH, &hidden)?;
	let read = prompt
		.write_all(b"Database password (hidden) ")
		.and_then(|()| prompt.flush())
		.and_then(|()| input.read_line(&mut line));
	tcsetattr(&input, TCSAFLUSH, &saved)?;
	writeln!(prompt)?;
	if read? == 0 || !line.ends_with('\n') {
		return Err("Password entry cancelled.".into());
	}
	line.pop();
	if line.chars().any(char::is_control) {
		return Err("Invalid password or entry cancelled.".into());
	}
	Ok(line)
}

pub(in super::super) fn password(db: &str) -> Result<String> {
	let pass = if io::stdin().is_terminal() {
		read()?
	} else {
		let mut s = String::new();
		io::stdin().read_line(&mut s)?;
		s.trim_end_matches(['\r', '\n']).to_string()
	};
	if (pass.is_empty() && !db.starts_with('/')) || pass.chars().any(char::is_control) {
		return Err("Valid database password required.".into());
	}
	Ok(pass)
}
