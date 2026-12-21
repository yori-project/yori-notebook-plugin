# Extensions verification on dev

20 December 2026 · [M10f](gates/M10f.md) · [Design](designs/registry.md)

This is the pre-correction baseline. See [subsequent checks](panel-corrections.md)
for the current build, fixture provenance and outstanding limits.

## Scope and baseline

API 4's usability baseline passed 1,273 app checks and 18 Notebook checks.
It had no Extensions page. The new scratch proof failed on the unknown
`extensions.open` command. The repeated invalid, missing and expired
policy regression failed before enforcement. Later runs exposed
unreachable compact removal, an unhandled model command and obsolete
executable retention. Each case passed after correction.

## Scratch app

Run `just check reproduce` for the standalone guest. The dev host's
separate Linux scratch harness consumes signed API 4 fixtures and the
public registry schema. It requires no access to this checkout and
contains no Notebook-specific production logic. The guest source and
API were unchanged for registry integration.

The registry and two-guest proofs used the same app SHA-256
`8b19e36687c640681fe09c15d34ea9d6459a14d39ec24b842b38cb1e2014613e`.
Within one running process the registry walkthrough used actual compiled
Rust Notebook bytes, native input and rendering, Linux isolation,
verified signed metadata and an encrypted scratch draft. The public
registry, GitHub responses, authority, publisher, clock, storage key and
browser handoff were simulated. No report was sent.

- Started unlisted. Opened the sidebar grid, rejected mismatched catalog
  bytes, searched for missing and matching terms, pressed Enter for
  details and Escape to go back. Approved the exact listing in the
  next signed generation. The earlier install review could no longer
  start a guest. Re-reviewed and granted only private storage.
- A hidden draft stayed hidden on returning from Extensions. Installed
  showed the saved release. Updates showed the replacement. Review
  started with no grants. A truncated executable left the prior signed
  index and encrypted draft byte-identical. Retrying restored the draft
  with the new verified digest and removed the previous executable.
- Report preview opened no link. The explicit public browser action
  produced a title and editable body with public metadata only.
  Security produced the fixed private advisory path. Known blocked
  releases were denied through Discover and mixed-case URL review.
- Restarted offline at 640 × 400. Installed allowed removal or a fresh
  update check. Cancel returned to details. The URL path displayed
  Remove on page one. Next, Previous, Cancel and Confirm removal worked
  with zero remaining cached executables and no guest or daemon.
- Screenshots include `invalid.png`, `discover.png`, `details.png`,
  `stale-review.png`, `updates.png`, `failed-update.png`, `report.png`,
  `blocked.png`, `offline.png`, `blocked-url.png` and `remove.png`.

## Checks and remaining limits

App formatting, Clippy, dependency checks and 1,278 tests passed with
66 skipped. The display matrix passed 11 tests each on X11 and Wayland.
The earlier [intermittent Wayland IME timeout](panel-verification.md)
remains unexplained. Passing reruns do not establish its resolution.
Notebook passed 18 tests, lint, dependency checks and reproducible builds.
The separate two-plugin proof checked zero remote machines, panes and
local daemon processes or sockets, including draft restore and grant
refusal. S-090 passed with the unchanged released 0.1.27 daemon,
including a stale transfer after a machine change.

Apple silicon app and test targets passed cross-target Clippy.
Operator fixtures included an arm64 structural check only. Real Mac
launch, signing, notarisation, Keychain and OS isolation, live release
installation, GitHub-hosted workflow runs, publishing setup and owner
acceptance remain unverified. No production credentials, push, release,
publication, installation on a personal device, sync or Preview work.

## Native Notebook candidate · 21 December

[Design](designs/candidate.md) and handoff materials reviewed separately.
The original tree lacked release copy, a screenshot and a staging job.
The new workflow passed actionlint 1.7.12 locally. On Apple silicon with
a macOS 13 deployment target, `just check reproduce` passed 20 tests,
formatting, Clippy, doctests and dependency checks. An initial advisory
download timed out. The online retry passed. The native executable
and Results example each matched a separate build byte for byte.

The staging step produced identical five-file directories from both
builds. For v0.4.0 the files in `target/candidate/` measured as follows.

| Name | Bytes |
| --- | ---: |
| panel-v4-aarch64-apple-darwin | 385152 |
| README.md | 1162 |
| RELEASE-NOTES.md | 431 |
| screenshot-1.png | 68044 |
| version.txt | 7 |

Local pre-distribution executable SHA-256 was
`fd6e9a1114a1123f527f8b817ad212d2a8f901eee38caee6d7fd48c6ca638bc8`.
This is test evidence only. Derive the publisher digest from the final
signed executable. A missing README and a symlinked README each stopped
staging. Appending a byte failed the reproduction comparison.

The screenshot shows invented garden notes in the Mac app's isolated
API 4 test harness. The native renderer drew the panel content region
directly into a 768 by 1574 RGBA PNG without window chrome, fixture
labels or terminal content. No personal session was used. The screenshot
and release copy are in `release/`. No hosted workflow, distribution
signature, notarisation, publication or live install was attempted.
