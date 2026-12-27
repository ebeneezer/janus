// SPDX-License-Identifier: GPL-3.0-or-later
use super::*;
pub(super) async fn ask(port: u16, op: u8, arg: String) -> Result<String, BoxError> {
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
	Ok(answer)
}
