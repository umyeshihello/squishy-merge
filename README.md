<div align="center">

<img src="docs/images/banner.png" alt="Squishy Merge: soft bodies, hard choices" width="100%">

### Every blob is alive. Every pile is a disaster. Every merge is *delicious*.

[![Build](https://github.com/umyeshihello/squishy-merge/actions/workflows/build.yml/badge.svg)](https://github.com/umyeshihello/squishy-merge/actions/workflows/build.yml)
![Android 8+](https://img.shields.io/badge/Android-8%2B-7ED957?logo=android&logoColor=white&labelColor=22303c)
![Rust](https://img.shields.io/badge/Rust-powered-FF6B6B?logo=rust&logoColor=white&labelColor=22303c)
![Under 4 MB](https://img.shields.io/badge/APK-under_4_MB-4D9DFF?labelColor=22303c)
![No ads](https://img.shields.io/badge/ads-absolutely_not-A77BFF?labelColor=22303c)

**[⬇️ Download the APK](https://github.com/umyeshihello/squishy-merge/releases/latest)** &nbsp;·&nbsp; [How to play](#-how-to-play) &nbsp;·&nbsp; [Build it](#-build-it-yourself)

</div>

<br>

<table>
<tr>
<td width="50%" align="center"><img src="docs/images/gameplay.gif" alt="Dragging to aim and launching blobs into the pile" width="100%"></td>
<td width="50%" align="center"><img src="docs/images/chain.gif" alt="A chain of eight merges ending in a 1024" width="100%"></td>
</tr>
<tr>
<td align="center"><b>Aim. Fling. Squish.</b></td>
<td align="center"><b>One shot. Eight merges. A 1024.</b></td>
</tr>
</table>

<div align="center"><sub>Rendered by the real game with a bot playing. The chain is its best from twelve games, not staged.</sub></div>

## 🫧 What makes it squish

- **Real soft bodies.** Nothing here is a circle pretending. Every blob is a stretchy skin around a filling that refuses to be compressed, solved 360 times per second.
- **Twins crave each other.** Matching numbers reach out, pull together and snap into something bigger, even in mid-air.
- **Chain reactions.** One perfect shot can ripple through the entire pile.
- **Your power, your problem.** Place a blob gently, or launch it like a cannonball and live with the consequences.
- **Made of math.** No image files and no sound files. Every pixel is drawn live and every pop is synthesized at start-up.
- **Zero nonsense.** No ads, no accounts, no internet permission.

## 🎨 Eleven moods, one pile

<table>
<tr>
<td width="42%"><img src="docs/images/styles.gif" alt="The same pile in all eleven styles" width="100%"></td>
<td>

You start with **Fruit Bowl**. The other ten are locked behind achievements:

| Do this | Get this |
| --- | --- |
| Merge two blobs | Milk Bar |
| Make a 256 | Tide Pool |
| Merge a 16 on the bar | Moss |
| Merge a 16 in mid-air | Lava Lamp |
| Chain 4 merges | Blueprint |
| Make a 2048 | Newsprint |
| Lose with a score of 0 | Arcade |
| Chain 6 merges | Sherbet |
| Make an 8192 | Desert |
| Finish a sprint | Champion |

</td>
</tr>
</table>

## 🎮 How to play

1. **Drag anywhere** to aim. A longer drag shoots harder.
2. **Let go** to launch.
3. **Changed your mind?** Let go back in the ring where you started, or drag up to the top bar.
4. **Match numbers** to merge them. Faint numbers score only after their first merge.
5. **Protect the bumpers.** When the pile shoves both of them in at once, it's over.

| Mode | The deal |
| --- | --- |
| **Classic** | A narrow box and a high score to chase. |
| **Wide** | More room, longer runs, bigger blobs. |
| **Sprint** | Race to 8192, then slam both bumpers to stop the clock. |
| **Tilt** | Tip your phone and gravity goes with it. |

### Tilt: the box is in your hands

<table>
<tr>
<td width="42%"><img src="docs/images/tilt.gif" alt="The pile sliding from side to side as the phone tips" width="100%"></td>
<td>

Lean left and the whole pile slides left. Lean right and here it comes again.

Roll twins into each other, clear a landing spot, or rescue a bumper that's about to give in. The little level under the box shows where gravity is pointing.

On a computer, the left and right arrow keys do the tipping.

</td>
</tr>
</table>

### The screens

<div align="center">
<img src="docs/images/title.png" alt="Title screen" width="30%">
&nbsp;
<img src="docs/images/style-picker.png" alt="Style picker" width="30%">
&nbsp;
<img src="docs/images/game-over.png" alt="Game over with a new best score" width="30%">
</div>

## 📲 Install

Grab the APK from the [latest release](https://github.com/umyeshihello/squishy-merge/releases/latest), open it on your phone and allow installs from unknown sources. It needs Android 8 or newer. Updates install over the old version and keep your saved run.

Want the very newest commit? It's always in [`latest-build`](https://github.com/umyeshihello/squishy-merge/releases/tag/latest-build).

## 🔧 Build it yourself

```sh
cargo run --release     # play on Linux
android/build.sh        # signed APK in target/apk/
```

<details>
<summary><b>Setup, tests and signing</b></summary>

<br>

The APK build needs the three Rust targets, a JDK, and an Android SDK with an NDK, build tools and platform 35:

```sh
rustup target add aarch64-linux-android armv7-linux-androideabi x86_64-linux-android
```

Checks:

```sh
cargo test --lib                            # unit tests
cargo clippy --all-targets --all-features   # lints
cargo run --release --bin soak 5 classic    # a bot plays whole games and checks the physics
docs/render.sh                              # re-render every picture on this page
```

The first APK build creates a signing key at `~/.android/squishy-merge.jks`. Keep it: Android only installs updates signed with the same key.

</details>

<details>
<summary><b>A tour of the code</b></summary>

<br>

| Path | Purpose |
| --- | --- |
| `src/sim/` | Physics and rules. No graphics or platform code. |
| `src/sim/config.rs` | Every physics constant in one place. Go wild. |
| `src/session.rs` | One run: simulation, aiming, effects, autosave. |
| `src/app.rs` | Main loop and screen changes. |
| `src/screens/` | Title, game, pause and styles screens. |
| `src/draw/` | Canvas, meshes, text and the look of the blobs. |
| `src/synth.rs` | Every sound effect, as math. |
| `src/platform.rs` | The only place with Android-specific Rust. |
| `src/showcase.rs` | Renders the footage on this page. |
| `android/` | Activity, manifest, resources and the APK build script. |

</details>

<details>
<summary><b>What happens on every commit</b></summary>

<br>

[GitHub Actions](.github/workflows/build.yml) checks formatting, lints and tests, then builds the APK and attaches it to the run. On `main` it also refreshes `latest-build`, and a new version number in `Cargo.toml` publishes a new release.

</details>

## 💛 Credits

The rules are modelled on **[sobosuba](https://sobosuba.com)** by keepeetron, the original ultra-squishy merge game. If you like this, buy that. Squishy Merge is an unofficial fan project with its own code, art and sounds, and it isn't affiliated with or endorsed by keepeetron.

Built with [macroquad](https://macroquad.rs). The font is Lilita One, under the [SIL Open Font License](assets/OFL.txt).
