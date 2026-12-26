// SPDX-License-Identifier: GPL-3.0-or-later
//! Android bridge (JVMS §4).
use super::{Path, Result, env, fs, run};
#[path = "bridge/provider.rs"]
mod provider;

fn words(class: &mut Vec<u8>, values: &[u16]) {
	class.extend(values.iter().flat_map(|v| v.to_be_bytes()));
}

/// Emit both Android bridge classes.
pub(super) fn compile(dir: &Path) -> Result<()> {
	let mut class = vec![0xca, 0xfe, 0xba, 0xbe];
	words(&mut class, &[0, 52, 12]); // Version 52, constant pool slots 1..=11
	for text in [
		"de/oldfire/janus/preview/JanusActivity",
		"android/app/NativeActivity",
		"<init>",
		"()V",
		"Code",
		"onActivityResult",
		"(IILandroid/content/Intent;)V",
	] {
		class.push(1); // CONSTANT_Utf8, ASCII only
		words(&mut class, &[text.len().try_into()?]);
		class.extend(text.as_bytes());
	}
	class.extend([7, 0, 1, 7, 0, 2]); // #8 this class, #9 superclass
	class.extend([12, 0, 3, 0, 4]); // #10 constructor name and type
	class.extend([10, 0, 9, 0, 10]); // #11 superclass constructor
	words(&mut class, &[0x21, 8, 9, 0, 0, 2]); // Public, no interfaces or fields, two methods
	words(&mut class, &[1, 3, 4, 1, 5, 0, 17]); // Public constructor with Code attribute
	words(&mut class, &[1, 1, 0, 5]); // Stack, locals, code length
	class.extend([0x2a, 0xb7, 0, 11, 0xb1]); // aload_0, invokespecial #11, return
	words(&mut class, &[0, 0]); // No exceptions or code attributes
	words(&mut class, &[0x104, 6, 7, 0]); // Protected native onActivityResult
	words(&mut class, &[0]); // No class attributes
	fs::write(dir.join("JanusActivity.class"), class)?;
	provider::write(dir)?;
	run(
		"d8",
		dir,
		&[
			"--release",
			"--min-api",
			"29",
			"--lib",
			&env::var("ANDROID_JAR")?,
			"JanusActivity.class",
			"Capture.class",
		],
	)
}
