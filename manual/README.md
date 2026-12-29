<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Janus User Manual

[Open the Janus User Manual (PDF)](manual.pdf)

## Coverage

The manual covers Janus 0.1.88. The review used the following revisions.

| Component | Revision | Areas checked |
| --- | --- | --- |
| Linux server | `034f71f` | Installation, HTTPS invitation, Hive, Borg, catalog, database, maintenance and updates |
| Linux client | `034f71f` | HTTP access, browser approval and recovery, QR enrollment, backup, compression, restore and scheduling |
| Android ARM64 build 34 | `2111a9d` | APK, QR and photo entry, browser approval, server pairing, catalog, management and updates |

The review compared the installer, Rust services, Android integration
and Svelte controls. Both web builds ran in Chromium with fictitious
data. The Android examples used a simulated WebView message channel and
camera input. Transfer rates are examples. This review did not install
packages, exercise a physical phone or run live backups and restores.

## Rebuild

Run twice in this directory with TeX Live, Latin Modern, TikZ, fancyhdr,
geometry and hyperref installed. Poppler verifies the result.

```console
pdflatex -no-shell-escape -interaction=nonstopmode -halt-on-error manual.tex
pdflatex -no-shell-escape -interaction=nonstopmode -halt-on-error manual.tex
pdfinfo -custom manual.pdf
pdfinfo -dests manual.pdf
```

Commit the rebuilt PDF with the manual sources. Update screenshots with
the built Svelte interface and synthetic data only. Place numbered markers
in the LaTeX sources so the underlying images stay intact. Check the
contents, bookmarks, footer links and page references in the changelog.
The manual is independent of product builds and releases.
