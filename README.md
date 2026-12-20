# Vision Client

A Minecraft launcher client by **FIRE** — light blue & white theme, cat logo,
one-click packaged and pre-configured mods.

Vision Client is a rebranded fork of
[Polyfrost's OneClient / OneLauncher](https://github.com/Polyfrost/OneLauncher),
used under the GPL-3.0 license. Original copyright and attribution are kept in
`LICENSE` and `ATTRIBUTION.md`; this fork's source is distributed under the
same license. See `VISION-CLIENT.md` for exactly what was changed, what still
runs on Polyfrost's backend, and the free-cosmetics plan.

## Building & Running

Requires **Rust 1.97+** (via [rustup](https://rustup.rs/)) and internet on the
first build so Cargo can download dependencies.

```sh
# Run the app
cargo run -p oneclient_app

# Build a release binary
cargo build -p oneclient_app --release
```

## Packaging (Windows installer etc.)

Installers are produced with **cargo-packager**; config lives in
`packages/oneclient_app/Cargo.toml` under `[package.metadata.packager]`.

```sh
cargo install cargo-packager --locked
cargo build --release -p oneclient_app
cargo packager --release -p oneclient_app --formats nsis   # Windows
# macOS: app,dmg    Linux: deb,appimage
```

Self-update is currently disabled (see `VISION-CLIENT.md`) until Vision Client
has its own signed release feed.
