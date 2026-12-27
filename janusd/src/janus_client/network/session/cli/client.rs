// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
mod bootstrap;
mod display;
mod transport;

pub(crate) async fn command() -> Option<Result<(), BoxError>> {
	let mut args = std::env::args().skip(1);
	let op = match args.next()?.as_str() {
		"--web-code" => b'C',
		"--approve-join" => b'J',
		"--recover-browser" => b'R',
		"--issue-client" => b'I',
		"--setup-client" => b'S',
		"--enroll-client" => b'E',
		"--web-bootstrap" => b'B',
		_ => return None,
	};
	Some(run(op, args.collect()).await)
}
async fn run(op: u8, args: Vec<String>) -> Result<(), BoxError> {
	let mut it = args.into_iter().peekable();
	let first = matches!(op, b'E' | b'B') && it.next_if(|s| s == "--first").is_some();
	if first || op == b'C' || op == b'R' && !std::io::IsTerminal::is_terminal(&std::io::stdout()) {
		display::pipe(1)?;
	}
	let arg = match op {
		b'J' => it.next().ok_or("missing browser challenge")?,
		b'I' => {
			display::pipe(1)?;
			it.next().ok_or("missing issuer")?
		}
		b'S' | b'E' => display::read(op)?,
		_ => String::new(),
	};
	let port = it.next().as_deref().unwrap_or("8420").parse()?;
	if it.next().is_some() || arg.len() > 16384 {
		return Err("invalid installer input".into());
	}
	if first {
		if op == b'E' {
			transport::ask(port, op, arg).await?;
		}
		let answer = transport::ask(port, b'F', String::new())
			.await
			.map_err(|_| "First access unavailable. Use --recover-browser for a paired client.")?;
		return bootstrap::page(&answer);
	}
	if op == b'B' {
		return Err("Use --web-bootstrap --first or --recover-browser.".into());
	}
	display::show(op, &transport::ask(port, op, arg).await?)
}
