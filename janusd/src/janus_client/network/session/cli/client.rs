// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
mod bootstrap;
mod display;
mod transport;

pub(crate) async fn command() -> Option<Result<(), BoxError>> {
	let mut args = std::env::args().skip(1);
	let op = match args.next()?.as_str() {
		"--web-code" => b'C',
		"--recover-browser" => b'R',
		"--web-certificate" => b'P',
		"--issue-client" => b'I',
		"--setup-client" => b'S',
		"--enroll-client" => b'E',
		"--web-ca" => b'A',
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
			.map_err(|_| "First access unavailable. Check pairing and HTTPS. For a new client without trusted HTTPS, supply a QR image to --enroll-client --first.")?;
		let (data, link) = answer.split_once('|').ok_or("invalid installer reply")?;
		return bootstrap::page(data, Some(link));
	}
	let answer = transport::ask(port, op, arg).await?;
	if op == b'B' {
		bootstrap::page(&answer, None)
	} else {
		display::show(op, &answer)
	}
}
