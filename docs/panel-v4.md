# Writing a Rust panel with API 4

Start with [the minimal executable](../examples/starter.rs). See
[the offline results list](../examples/results.rs) for filtering and
expandable details, and [Notebook](../src/notebook.rs) for persisted
records, multiple editors and a board. The same unpublished
[yori-panel-api](../panel-api/README.md) crate serves all three.
It has no dependency on Yori's app, client or daemon.

## Add a panel example

1. Copy `examples/starter.rs` to a new example in this workspace. Give
   your records a Rust type. Pass a closure to `serve` that accepts an
   `Event` and returns `Some(View)` or `None` on invalid input.
2. On `Open`, validate the opaque state and then overlay saved fields.
   No fields means no draft supplied. A supplied empty string is a
   deliberate edit. Return all supplied IDs and values in order.
   Reject unknown state instead of resetting it.
3. On `Submit`, apply the complete edit set to the current records before
   changing selection. Use stable IDs for fields and actions. Return a
   complete ordered view and its new private state after each event.
4. Test your update function, including restoration and refusals. Run
   `just check reproduce` and exercise the compiled example over pipes.
   Use only your own reviewed code for these unsandboxed developer tests.

```sh
printf '%s\n' '{"api":4,"turn":0,"action":{"kind":"open"},"fields":[],"state":""}' | cargo run --locked --quiet --example starter
printf '%s\n' \
  '{"api":4,"turn":0,"action":{"kind":"open"},"fields":[],"state":""}' \
  '{"api":4,"turn":1,"action":{"kind":"submit","id":1},"fields":[{"id":7,"value":"parser"}],"state":""}' \
  '{"api":4,"turn":2,"action":{"kind":"submit","id":3},"fields":[{"id":7,"value":"parser"}],"state":""}' \
  | cargo run --locked --quiet --example results
```

The first command returns a single text component. In the second,
three checks become one and then the failing check shows its detail.
A test host needs reviewed, locally pinned fixture bytes and a trusted
test descriptor. There is no dynamic registration. The portable manifest
binds the publisher to the module digest and source revision. Yori owns
the sandboxed runner on each platform.
A signed Yori approval applies to one release. Unlisted releases require
explicit install consent under current signed policy. A signed block
denies both the release and its executable bytes. Neither route grants
permissions. See [registry submission](registry.md).

## Wire contract

The adapter reads UTF-8 JSON from stdin and flushes one reply to stdout
per line. Each object is at most 2 MiB before LF. Reserve stdout for
the protocol. The host discards stderr. The smallest exchange is

```json
{"api":4,"turn":0,"action":{"kind":"open"},"fields":[],"state":""}
{"api":4,"turn":0,"components":[{"kind":"text","label":"Ready"}],"state":""}
```

The host opens with turn zero and an open action. Later requests increment
the u64 turn, carry empty state and one action from the preceding view.
Send every input as an object with id and value in view order, including
off-screen fields. Each reply echoes the turn. The app stores the API,
field drafts and opaque state per identity. Only the app owns keys.

| kind | Required payload | Use |
|---|---|---|
| heading | label | Title |
| section | label, items | Title with one or two secondary buttons |
| text | label | Plain text |
| input | id, label, multiline, value | Native editor with optional single-line `enter` action ID |
| actions | items | One to four buttons |
| list | label, items | Zero or more selectable rows |
| columns | lists | One to three lists, each with id, label and items |
| board | lists, selected | At most one board. One to three columns with distinct nonzero u16 IDs. Selected is a visible item ID or zero. |

The tagged action `{"kind":"move","item":10,"column":2}` moves a
visible board item to a different column. Apply the pending fields to
the previously selected record first. The item can be unselected.
The host maps drag and Ctrl+Left/Right to this event.
`{"kind":"selection","text":"sample"}` and
`{"kind":"project","name":"garden"}` are one-shot events confirmed
by the user. They carry a visible terminal selection or folder basename
only. The guest cannot request pulls or learn the source machine.
Handle these via Event::Selection and Event::Project. All non-opening
events carry all fields. The adapter rejects unknown event shapes.

Each item has id and label. No recursion. Use 1–24 components, at most
8 inputs and 128 actions in total, with unique nonzero u16 IDs shared
across both. No control is mandatory. The first button of the first
actions group is primary. Tab cycles inputs. Enter runs the primary
action or inserts LF in a multiline field. Command+Enter submits there.
For a different Enter action in a single-line editor, set `enter: Some(id)`
and put the action in an `actions` group of one or two buttons immediately
after that editor. Yori keeps them on the same row. Use `enter: None`
to omit the binding. Secondary section buttons count towards the same ID
and action limits and can never be implicit Enter targets. For example,
a filter can appear below a group title with a secondary reset control.

```json
[
  {"kind":"section","label":"Records","items":[{"id":1,"label":"Reset"}]},
  {"kind":"input","id":2,"label":"Filter","value":"","multiline":false,"enter":3},
  {"kind":"actions","items":[{"id":3,"label":"Apply"}]}
]
```

When hiding an editor, retain its draft in private state. Reopening an
older snapshot must first return all saved inputs in the original order.
Notebook restores four-field snapshots into column editing and returns to
the previous list or board on Back. Ordinary views use three fields.

The host paginates rows, draws plain text and owns focus and composition.

Use nonblank labels. Labels and single-line values allow 256 UTF-8 bytes,
multiline values 8192 with LF. Opaque state allows 640 KiB before outer
escaping. No other control characters. Unexpected, duplicate or positional
fields, bad versions, partial messages, unlisted actions and stale turns
end the instance. The host independently checks each reply and refuses
a changed draft on opening. A failed restore preserves the last snapshot.
Use a fresh state format for incompatible versions. A storage grant
allows local snapshots in a file readable by the user's account.
Without one, state lives in memory.
Declare only required optional scopes. Never assume a grant.

There is no session, machine, terminal, clipboard, path, key, process
or network API. The app must enforce OS isolation before launch.
Complete each exchange within five seconds of elapsed time. Block
while waiting for input. On Mac and Linux the app stops a guest after
100 ms of CPU use at startup or in any one idle interval. Sleeping does
not consume CPU time. The emergency cutoff is one CPU hour over the
guest's lifetime. See the [host safeguards](gates/M10f.md#host-safeguards)
and the [design](designs/panel-approval.md) for lifecycle and trust
boundaries.
