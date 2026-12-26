// SPDX-License-Identifier: GPL-3.0-or-later
//! A non-exported ContentProvider. Only openFile crosses the JNI bridge.
use super::{Path, Result, fs, words};
#[path = "provider/methods.rs"]
mod methods;

pub(super) fn write(dir: &Path) -> Result<()> {
	let mut c = vec![0xca, 0xfe, 0xba, 0xbe];
	words(&mut c, &[0, 52, 26]);
	for s in [
		"de/oldfire/janus/preview/Capture",
		"android/content/ContentProvider",
		"<init>",
		"()V",
		"Code",
		"onCreate",
		"()Z",
		"openFile",
		"(Landroid/net/Uri;Ljava/lang/String;)Landroid/os/ParcelFileDescriptor;",
		"getType",
		"(Landroid/net/Uri;)Ljava/lang/String;",
		"image/jpeg",
		"query",
		"(Landroid/net/Uri;[Ljava/lang/String;Ljava/lang/String;[Ljava/lang/String;Ljava/lang/String;)Landroid/database/Cursor;",
		"insert",
		"(Landroid/net/Uri;Landroid/content/ContentValues;)Landroid/net/Uri;",
		"delete",
		"(Landroid/net/Uri;Ljava/lang/String;[Ljava/lang/String;)I",
		"update",
		"(Landroid/net/Uri;Landroid/content/ContentValues;Ljava/lang/String;[Ljava/lang/String;)I",
	] {
		c.push(1);
		words(&mut c, &[s.len().try_into()?]);
		c.extend(s.as_bytes());
	}
	// Classes 21,22. Constructor 23,24. MIME string 25. No more constants.
	c.extend([7, 0, 1, 7, 0, 2, 12, 0, 3, 0, 4, 10, 0, 22, 0, 23, 8, 0, 12]);
	words(&mut c, &[0x21, 21, 22, 0, 0, 8]);
	methods::add(&mut c);
	fs::write(dir.join("Capture.class"), c)?;
	Ok(())
}
