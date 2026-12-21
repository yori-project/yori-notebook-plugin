# T10f.2 — Notebook board

Historical design. [T10f.3](reusable-panels.md) supersedes the package,
view and snapshot contract. Retain earlier isolation and trust requirements.

[Gate M10f](../gates/M10f.md) · Implemented on dev, pending native Mac acceptance, 2026-12-20.

1. One ordered set of notes. A stable card selects the same title, body
   and lane. No duplicate boards. New saves the current record before
   selecting a blank one. Save and move apply both fields. Select commits
   the draft and opens that record. Ideas and Done are two lanes.
2. Replace experimental v1 with native API 2, v0.2.0. One LF-delimited
   JSON turn ≤2 MiB. Input {api,turn,action,title,text,state}. Action zero
   opens once, restoring the opaque JSON snapshot and current draft or
   starting blank. Later turns increase by one, with empty state and one
   displayed action ID. Reply {api,turn,heading,title,text,buttons,lanes,
   state}. A lane has label and cards. Buttons and cards have distinct
   nonzero u16 id and label. Title and labels ≤256 UTF-8 bytes, body
   ≤8 KiB including LF, no other controls. Up to 4 buttons and 2 lanes.
   Cap the collection to ensure the serialized snapshot stays within
   640 KiB even after JSON escaping. Reject malformed or oversized input
   and incompatible versions. No fallback or migration of ephemeral v1.
3. Guest holds records only in memory. The app alone encrypts state and
   drafts, enforces permissions, checks the package and confines the process.
   No filesystem, key, daemon, terminal or network access. Failed exchanges
   end the process. Reopen the last complete state. No shared writes.
4. Standalone Mac arm64 prebuilt executable and Linux test target.
   Automatic ad hoc link only for local testing. Never publish, sign
   with an identity or trust that local executable for distribution.

## Review

Independent reviews on 2026-12-20 cleared implementation with these
clarifications. Require a matching turn, unique fields, one to four
buttons, at most two lanes with up to 64 cards each, unique IDs across
all controls. Assets panel-v2-aarch64-apple-darwin and
panel-v2-x86_64-unknown-linux-musl. Limit lines before LF. The opaque
state is a UTF-8 string measured before outer encoding. Bound the board
to 32 records with 8 KiB bodies so even all quotes and newlines fit
640 KiB after inner JSON escaping and 2 MiB on the wire. Reject bad
selection, fields or record counts. An intentionally empty draft wins
over saved text. Action zero opens only. The ad hoc build is fixture
only. No release without native evidence.

## Implementation review on dev

Review found that a derived struct parser could accept positional arrays.
A failing integration case reproduced this with an opening turn. The
adapter and restore path now require objects, including nested drafts,
and reject duplicate fields. Corrupt-state tests cover the actual record
shape and 33 records. The consuming app independently enforces the same
wire contract, drains accepted drafts when a window closes and retains
save errors on reopen.

Three integration scenarios passed, including a full escaped board.
The starter exchanged two turns over real pipes. The Linux static asset
and a cross-linked Apple silicon fixture each reproduced in two build
directories. The Mac fixture uses system import stubs and the linker's
automatic ad hoc signature. It has not been run on a Mac. Distribution
requires independent approval and validation of final signed bytes.
