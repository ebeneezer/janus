// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
mod bootstrap;
mod display;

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
	let mut it = args.into_iter();
	let arg = match op {
		b'I' => {
			display::pipe(1)?;
			it.next().ok_or("missing issuer")?
		}
		b'S' | b'E' => display::read(op)?,
		_ => String::new(),
	};
	if op == b'C' || op == b'R' && !std::io::IsTerminal::is_terminal(&std::io::stdout()) {
		display::pipe(1)?;
	}
	let port = it.next().as_deref().unwrap_or("8420").parse()?;
	if it.next().is_some() || arg.len() > 16384 {
		return Err("invalid installer input".into());
	}
	let raw = std::os::unix::net::UnixStream::connect_addr(&address(port)?)?;
	raw.set_nonblocking(true)?;
	let mut s = UnixStream::from_std(raw)?;
	let uid = std::fs::metadata("/proc/self")?.uid();
	if s.peer_cred()?.uid() != uid {
		return Err("run as the local Janus service account".into());
	}
	let answer = timeout(Duration::from_secs(12), async {
		s.write_u16((arg.len() + 1) as u16).await?;
		s.write_u8(op).await?;
		s.write_all(arg.as_bytes()).await?;
		let mut line = String::new();
		s.take(16386).read_to_string(&mut line).await?;
		Ok::<_, BoxError>(line)
	})
	.await??;
	if answer.is_empty()
		|| answer.len() > 16384
		|| answer.chars().any(char::is_control)
		|| op == b'C' && (answer.len() != 32 || !answer.bytes().all(|b| b.is_ascii_hexdigit()))
	{
		return Err("installer action refused".into());
	}
	if op == b'B' {
		bootstrap::page(&answer)
	} else {
		display::show(op, &answer)
	}
}
