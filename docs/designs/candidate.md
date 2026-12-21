# Notebook release candidate

[Locked scope](../gates/M10f.md) · 21 December

The source of truth is an immutable commit on protected main. Run
the locked native Apple silicon build and test suite from a clean
checkout. Rebuild in a second directory and compare bytes before
handing anything to a signer. Reject missing or changed artifacts.
Check the text, sample image and version with the exact built binary.
Version comes from Cargo. Never use an archive supplied by a PR.

A manual first-attempt main run may stage one short-lived
`notebook-unsigned` artifact. The five flat files are the pre-distribution
executable `panel-v4-aarch64-apple-darwin`, `README.md`, `RELEASE-NOTES.md`,
`screenshot-1.png` and `version.txt` (canonical tag plus LF). The
two Markdown files and screenshot come from reviewed source, the image
from a real Notebook panel showing invented content. Omit the test
header, machine names and terminal area when rendering the screenshot.
Record commit, run, artifact ID and archive SHA-256 for manual review.
A canceled or failed run cannot authorize signing. Start a new run
to retry. Pull requests run checks only, never upload a build.

Yori's separate protected release workflow verifies the handoff and
owns Apple signing, notarisation and publisher sealing. Notebook has
read-only source access, no release credentials, no publication step
and no persistent state. Registry approval stays independent.
