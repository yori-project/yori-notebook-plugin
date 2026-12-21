# Notebook roadmap

Status: **Agreed** for [M10f](gates/M10f.md) only.

- **T10f.1** Build the private note board, an unpublished Rust starter and
  the versioned native executable. Verify with N1–N3.
- Future gates require separate decisions for synchronisation,
  signing credentials and publication. No automatic terminal access.

- **T10f.2** Implement the approved Apple silicon app experience, native
  editing and board, verified package lifecycle and private offline state.
  No daemon changes. Production acceptance requires native Mac evidence.

- **T10f.3** Use the [generic panel API](designs/reusable-panels.md).
  Prove two independent guests in one daemonless app, then S-090 with
  the unchanged daemon. The initial compiled policy is superseded below.

- **T10f.4** Replace compiled approval with [signed approvals](designs/panel-approval.md)
  and explicit unlisted GitHub installs. Include operator withdrawal.
- **T10f.5** Mediate private storage, project context and explicit text
  selection per release. Keep the framework app-local.
- **T10f.6** Search, autosave, Kanban, custom columns, drag, keyboard
  moves, trash and undo in Notebook. Sync remains deferred.


- **T10f.7** Review release references and stage signed registry artifacts.
- **T10f.8** Browse and report from the native Extensions page.
- **T10f.9** Review replacements and enforce signed blocks. See the
  [locked scope](gates/M10f.md) and [design](designs/registry.md).
- **T10f.10** Prepare the [Notebook candidate](designs/candidate.md)
  on Apple silicon and verify N10 without live services.
