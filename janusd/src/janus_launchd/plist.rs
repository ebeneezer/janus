// SPDX-License-Identifier: GPL-3.0-or-later
use super::{BIN, CONFIG};

pub(super) fn job(user: &str, client: bool) -> String {
	let mode = if client { "<string>--client</string>" } else { "" };
	let credentials = if client {
		""
	} else {
		"<key>CREDENTIALS_DIRECTORY</key><string>/etc/janusd</string>"
	};
	format!(
		r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>Label</key><string>io.github.ebeneezer.janusd</string>
<key>ProgramArguments</key><array><string>{BIN}</string>{mode}</array>
<key>UserName</key><string>{user}</string>
<key>Umask</key><integer>63</integer>
<key>RunAtLoad</key><true/>
<key>KeepAlive</key><dict><key>SuccessfulExit</key><false/></dict>
<key>ThrottleInterval</key><integer>10</integer>
<key>EnvironmentVariables</key><dict>
<key>JANUSD_CONFIG</key><string>{CONFIG}</string>
<key>PATH</key><string>/usr/bin:/bin:/usr/sbin:/sbin:/opt/homebrew/bin:/usr/local/bin</string>
{credentials}
</dict></dict></plist>
"#
	)
}
