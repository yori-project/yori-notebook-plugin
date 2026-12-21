# T10f.1 — Notebook

Historical design. See [T10f.2](board.md) for Mac safeguards and
[T10f.3](reusable-panels.md) for current packages, views and snapshots.

[Gate M10f](../gates/M10f.md) · Status: **Built** (2026-12-19 UTC)

## Promises and threat model

1. One card per note, stable numeric identity. Editing or moving updates
   the record in place. Selecting another card commits the current draft.
2. Guest sees only the host form event. No storage,
   scripts, network or terminal integration. A hostile event must not
   edit the wrong card. The host necessarily sees the rendered view.
3. One independent native Rust package. No source or SDK dependency
   across checkouts. Use public panel API v1 only.

## State

One instance owns an ordered list of up to four notes (single-line text,
Ideas or Done) and selected index in memory. Start with one blank idea.
IDs are position plus a constant, never reordered or reused. The host
keeps unsubmitted text while hidden and across terminal machine changes.
No writes. Each window starts independently. Closing or a crash loses
the contents. No conflict resolution, storage or synchronisation.

## Messages and transitions

- Implementation proposal for v0.1.0 on Linux x86-64, a static Rust musl
  executable named panel-v1-x86_64-unknown-linux-musl. Host verifies the
  local platform pin and enforces isolation before executing. The plugin
  cannot enforce that boundary itself. Never run a downloaded file directly.
- One UTF-8 JSON object per line (4096 bytes excluding LF) on stdin and
  stdout. No other stream. Flush after each reply. Both directions include
  "api":1 and "turn":u64, starting at 0, increasing by one with the reply
  echoing the request number. Host checks displayed button revision and
  serialises actions. Guest rejects stale turns and repeated open.
- Additional input fields {"action":0,"text":""} open once. Later a displayed u16
  action and single-line text up to 256 bytes commit the selected note.
  Save keeps selection, Move toggles its lane, New appends and selects a
  blank idea while room remains, a card button selects its record.
  Validate before mutation. Exit on invalid input.
- Additional reply fields {"title":"…","text":"…","buttons":[{"id":1,"label":"…"}]}
  includes selected note text and buttons for actions and cards showing
  lane and preview. Up to eight distinct nonzero IDs. Each string at
  most 256 UTF-8 bytes, no control characters. Use bounded previews.
  No host command strings. The adapter doubles as an unpublished starter.

## How it fails

Malformed or out-of-order input, unknown fields or IDs, oversized
messages and overflow fail closed. Host rejects invalid replies, version
mismatch, excess resources or crashes. No automatic retries or installations.
An offline host can continue after load. No peer, daemon, machine switch,
restart or full disk event enters the API. Building or transferring a
partial package cannot satisfy a consumer's independent pin.

## Questions for the owner

No unanswered questions for the approved experiment. Any permission,
durability or distribution change needs its own decision.

## Review

Round 1 (2026-12-19 UTC), independent design reviewer. Clarified stale
button checks belong to the host. Superseded before code by the owner’s
native direction.

Round 2 (2026-12-19 UTC), independent reviewer cleared native design.
Cap lines before parsing, require LF and reject duplicate fields and
overflow. The app owns confinement and the absolute response deadline.

### Implementation review

The independent reviewer verified the package hashes, public message
contract and stable record identity. N1 now checks the lane after
reselection and that moving back keeps the original card ID. The
separate sandbox test executable checks process creation directly and
can return incomplete or empty output. It is never part of the asset.
