<!-- SPDX-License-Identifier: GPL-3.0-or-later -->
# Janus User Manual

[Open the Janus User Manual (PDF)](manual.pdf)

Run twice in this directory with TeX Live, Latin Modern, TikZ, fancyhdr,
geometry and hyperref installed. Poppler verifies the result.

```console
pdflatex -no-shell-escape -interaction=nonstopmode -halt-on-error manual.tex
pdflatex -no-shell-escape -interaction=nonstopmode -halt-on-error manual.tex
pdfinfo manual.pdf
```

Commit the rebuilt PDF with the manual sources. Update the screenshots with the built
Svelte interface and synthetic data only. Place numbered markers in the
LaTeX sources so the underlying images stay intact.
