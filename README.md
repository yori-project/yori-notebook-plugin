# Yori Notebook

Notebook is a Rust panel for Yori on Apple silicon and x86-64 Linux.
A note and its board card are the same record. The app owns the window
and local storage. The plugin gets only [API 4](docs/panel-v4.md)
messages. It runs on the app device even when a remote shell has focus.

![A garden sketch in Done and a reminder to hang lanterns in Ideas](release/screenshot-1.png)

**Development only.** Standalone default app builds hide panels and
Extensions. The following steps require a supported development build
with the explicit `panels` feature or the isolated harness.

## Use Notebook

In Jump anywhere choose **Extensions**. When Notebook is listed, use
**Discover** to review the screenshots, permissions and exact release.
**Official** describes maintenance. Approval is a separate decision.
Use **Installed** and **Updates** to review replacements. Blocks override
consent, even for offline copies. See [registry submission](docs/registry.md).

For a direct install choose **Install from URL** or **Private panel**. In the repository field,
type or paste `https://github.com/yori-project/yori-notebook-plugin`
with Yori’s paste shortcut (⌘V on Mac). A paste replaces the whole field.
Mixed case and a single trailing slash are accepted. Check the URL, then
choose **Review release**. Check the repository, version, source and signed
release fingerprint. Unlisted releases require **Install anyway**.
A missing release stops review. On Mac the app also needs a provisioned
independent sandbox probe.

- Choose **Allow saving on this device** to autosave locally. New notes
  use an unencrypted file readable by your account. Otherwise edits
  live only in memory until removal or window close. **Hide** keeps the
  session. Each new session asks again. To restore earlier private drafts,
  choose the same publisher and repository and allow storage again.
- Enter a title, Tab to the body and use Enter for a new line. Search
  titles and bodies with **Find** or Enter in **Search notes**. Clear
  the search and choose **Find** again for all records. **Board** and
  **List** use the same notes.
- Select a card or use **New note**. Drag a card to another column,
  click the move button or press Ctrl+Left/Right. Choose **Columns** on
  the **Board** header to add a third column or rename the selected
  card’s column. **Back** keeps an unfinished name. Use **Next** and
  **Previous** to navigate shorter windows.
- **Trash** keeps the record. **Undo trash** restores the last trashed note
  in its original column. Capacity is 32 records including trash, 256
  UTF-8 bytes per title and 8192 per body. If an edit exceeds the
  limit, click the field again to keep the unchanged text and continue.
- **Capture failed** means the notebook is full. No shared text was
  imported. Edit an existing note manually. Undo can free one slot only
  if the current record is an untouched blank created by trashing the
  last visible note. A retry always requires a new confirmation.
- While a panel is busy, wait for its reply. If prompted, refocus the
  intended input and retype. The host cannot safely forward text to an
  input that might now represent a different note.
- **Access** can revoke each grant. Revoking storage retains edits
  in memory and freezes the last private save. Confirm before discarding
  these changes. A project name or visible terminal selection needs a
  separate grant and explicit confirmation for each new note. Past shares
  cannot be recalled. There is no sync.

## Build and verify

For the portable release follow the [release handoff](docs/registry.md).
It produces one `panel-v4.wasm` for both systems.

For native tests use the pinned Rust toolchain, just, cargo-nextest and cargo-deny.
On Apple silicon use the native platform tools. Linux x86-64 tests also
need the x86_64-unknown-linux-musl Rust target. Use four test threads and
a capped scope on a shared builder.

```sh
export NEXTEST_TEST_THREADS=4
export MACOSX_DEPLOYMENT_TARGET=13.0
just check reproduce
```

The native build produces a single executable under target named
`panel-v4-aarch64-apple-darwin` or `panel-v4-x86_64-unknown-linux-musl`.
The build strips symbols, remaps paths, prints SHA-256 and compares
independent build directories. Local Mac linking is ad hoc for tests only.
Copy only reviewed, non-executable fixture files to a consumer. For distribution,
the publisher signs the exact target manifest with a digest derived from
the final Apple-signed bytes.

The [candidate workflow](.github/workflows/candidate.yml) checks pull
requests and prepares a review artifact only when dispatched manually
on protected main. See the [release handoff](docs/registry.md) for
required checks, review evidence and the separate signing step in Yori.

See the [roadmap](docs/roadmap.md), [gate](docs/gates/M10f.md),
[design](docs/designs/panel-approval.md), [scenarios](docs/scenarios.md),
[author guide](docs/panel-v4.md) and [verification report](docs/panel-verification.md).
