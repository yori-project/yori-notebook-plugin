# Rust panel authoring API

This unpublished workspace crate owns API 4 types and the ordered
stdin/stdout conversation. Its only direct dependencies are serde and
serde_json. Keep application semantics in each executable. See the
[author guide](../docs/panel-v4.md) for a working starter, component
limits, restoration rules and how to add a panel. Run `just test` at the
workspace root. The consumer must verify guest replies independently.
