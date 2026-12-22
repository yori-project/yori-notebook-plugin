# Notebook registry submission

Notebook uses the same API 4 manifest and typed Rust interface as other
extensions. Keep the id, canonical repository and publisher key stable
across versions. Check that the new version accepts prior
snapshots and echoes unsaved fields. Run `just check reproduce`.

## Prepare a portable release

Follow the catalogue's [portable release guide](https://github.com/yori-project/plugins/blob/main/docs/portable.md).
Build the reviewed revision twice on x86-64 Linux. The publisher signs
the source commit, version, module digest and requested scopes. Review
the files in `release/` alongside the module. Point the catalogue's
`sources/notebook` submodule at the signed commit.

## Prepare a native candidate

Use a reviewed commit on protected main. Require maintainer review of
the workflow, toolchain, build inputs and release materials. Keep the
Apple identity, Notebook publisher key and registry authority outside
this repository.

1. Check the version in Cargo.toml. The workflow writes its tag in
   `version.txt`. The release asset name tracks the panel API target.
2. Update `release/README.md` for the in-app preview and
   `release/RELEASE-NOTES.md` for the exact UTF-8 GitHub release body.
   Preserve the trailing newline. Review `release/screenshot-1.png`
   for the current native UI, invented notes and absence of personal
   or terminal content.
3. After the PR checks pass, dispatch **Notebook candidate** on main.
   The job pins its triggering SHA, tests the build on Apple silicon
   and compares the executable and example bytes from two builds.
   A successful first attempt uploads the five-file
   `notebook-unsigned` artifact for seven days. Use a new dispatch if
   the run fails or expires. A rerun cannot stage an artifact.
4. Review the source commit and compare the artifact ID, archive SHA-256
   and run ID against the summary before handing them to the protected
   Yori signing workflow. The pre-distribution executable has only the
   linker's local signature. The approved job must sign and notarise
   the executable and seal the manifest against the final bytes.

## Submit the published version

Never use test assets for a public submission. A stable portable release
needs `panel-v4.wasm` and `yori-panel-wasm32-wasip1.json`. A native
Mac candidate needs its signed, notarised executable and corresponding
publisher manifest. Include a concise README.md asset, the exact release
body and one to three numbered screenshots starting with screenshot-1.png.
Use invented examples without personal content. Keep each PNG under
256 KiB, at most 2048 × 2048, static RGB8 or RGBA8 with visible pixels
after transparency expansion. All entries share a 16 Mi pixel and 2 MiB
serialized catalog budget.

Submit a reference to `official/notebook/plugin.toml` through the public
[registry contribution process](https://github.com/yori-project/plugins/blob/main/CONTRIBUTING.md).
Pin the exact signed fingerprint, README, notes and screenshot hashes.
Do not include binaries or signing credentials. Listing is independent
of release approval and all three local grants. The host mediates
installation, replacement, storage and user-initiated reports.
See [offline evidence](registry-verification.md).

See the [native candidate measurements](registry-verification.md#native-notebook-candidate--21-december)
for a local rehearsal and the exact staged files.
