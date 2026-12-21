target := if os() == "macos" { "aarch64-apple-darwin" } else { "x86_64-unknown-linux-musl" }
asset := "panel-v4-" + target
registry := env("CARGO_HOME", home_directory() / ".cargo")
link := if os() == "macos" { "-C link-arg=-Wl,-no_uuid" } else { "" }

build out="target":
    RUSTFLAGS="--remap-path-prefix={{registry}}=/cargo --remap-path-prefix=$PWD=/src {{link}}" cargo build --locked --release --target {{target}} --target-dir {{out}}
    cp {{out}}/{{target}}/release/yori-notebook-plugin {{out}}/{{asset}}
    shasum -a 256 {{out}}/{{asset}}

examples out="target":
    RUSTFLAGS="--remap-path-prefix={{registry}}=/cargo --remap-path-prefix=$PWD=/src {{link}}" cargo build --locked --target {{target}} --release --examples --target-dir {{out}}
    shasum -a 256 {{out}}/{{target}}/release/examples/results

reproduce: build
    just build target/repro
    cmp target/{{asset}} target/repro/{{asset}}
    just examples
    just examples target/repro
    cmp target/{{target}}/release/examples/results target/repro/{{target}}/release/examples/results


test:
    cargo nextest run --locked --workspace --all-targets
    cargo test --workspace --locked --doc

quick:
    cargo fmt --all --check
    cargo clippy --workspace --locked --all-targets -- -D warnings
    just test

check: quick build examples
    cargo deny check -D no-license-field

# Linux builder only. Supply reviewed local import stubs for the cross-link.
fixtures: reproduce
    CARGO_PROFILE_RELEASE_OPT_LEVEL=z just build target/update
    CARGO_PROFILE_RELEASE_OPT_LEVEL=z just build target/update-repro
    cmp target/update/{{asset}} target/update-repro/{{asset}}
    just cross
    just cross target/repro
    cmp target/aarch64-apple-darwin/release/yori-notebook-plugin target/repro/aarch64-apple-darwin/release/yori-notebook-plugin
    cmp target/aarch64-apple-darwin/release/examples/results target/repro/aarch64-apple-darwin/release/examples/results

cross out="target":
    MACOSX_DEPLOYMENT_TARGET=13.0 SDKROOT="$PWD/target/MacOSX.sdk" RUSTFLAGS="--remap-path-prefix={{registry}}=/cargo --remap-path-prefix=$PWD=/src -Clinker=rust-lld -Clinker-flavor=ld64.lld -Clink-arg=-no_uuid -Lnative=$PWD/target/MacOSX.sdk/usr/lib" cargo build --locked --release --target aarch64-apple-darwin --target-dir {{out}} --bin yori-notebook-plugin --example results
