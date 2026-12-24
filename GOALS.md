<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# janusd project goals

Apply these goals to every change.

- **Maximum speed.** Optimize janusd for maximum speed. Measure performance on representative workloads.
- **Maximum security.** Encrypt all communication between janusd instances. Never fall back to plaintext.
- **Database performance.** Maximize throughput and minimize latency when communicating with the database backend.
- **Current frameworks.** Use the latest stable releases of all direct Rust and web dependencies for each build. Stop if they cannot be verified or used.

## Protected infrastructure

- **Web user experience.** Preserve the UX of the web interface. Obtain the maintainer's approval before changing it.
- **Runtime files.** Before adding any file required to run the janusd core in either server or client mode, explain its purpose and why the existing files cannot serve it. Obtain explicit approval from the maintainer for each addition.
- **Minimum file count.** Minimize the files required for each running instance. Whenever an AI assistant identifies a way to reduce their number, present a concrete proposal to the maintainer with the expected reduction and trade-offs.
