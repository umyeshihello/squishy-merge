# Squishy Merge

A soft-body merge game for Android, written in Rust with [macroquad](https://macroquad.rs).

Blobs slide in through the side walls and wait on a bar. Drag anywhere to aim, let go to
shoot. To cancel, let go back in the ring where the drag started, or above the box. Two blobs with the same number merge into the next one. Faint numbers have not merged
yet and do not score. Nearby blobs with the same number pull on each other. The run ends when the pile pushes in both bumpers at once.

The code, physics tuning, colours and sounds were made for this project. The rules are modelled
on [sobosuba](https://sobosuba.com) by keepeetron, but no code or assets from it are used.

## Layout

| Path | Purpose |
| --- | --- |
| `src/sim/` | Physics and rules. No graphics or platform code. |
| `src/sim/config.rs` | Every tuning constant in one place. |
| `src/session.rs` | One run: simulation, aiming, effects, autosave. |
| `src/app.rs` | Main loop and screen changes. |
| `src/screens/` | Title, game, pause and styles screens. |
| `src/draw/` | Canvas, meshes and the look of the box and blobs. |
| `src/platform.rs` | The only place with Android-specific Rust. |
| `src/bin/soak.rs` | A bot that plays whole games and checks invariants. |
| `android/` | Activity, manifest, resources and the APK build script. |

## Commands

```sh
cargo run --release                      # play on the desktop
cargo test --lib                         # unit tests
cargo clippy --all-targets               # lints
cargo run --release --bin soak 5 classic # headless soak test
android/build.sh                         # signed APK in target/apk/
```

The first APK build creates a signing key at `~/.android/squishy-merge.jks`. Keep it: Android
only installs updates signed with the same key.

## Licences

The font is Lilita One, under the SIL Open Font License (`assets/OFL.txt`).
