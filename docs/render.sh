#!/usr/bin/env bash
# Render the pictures in the README from the real game. Needs ffmpeg and xvfb-run.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
images="$root/docs/images"
work="$(mktemp -d)"
trap 'rm -rf "$work"' EXIT
mkdir -p "$images"
# Keeps the bot's saves away from your own.
export XDG_DATA_HOME="$work/data"

# render <scene>
render() {
    mkdir -p "$work/$1"
    xvfb-run -a -s '-screen 0 2560x1760x24' "$root/target/release/showcase" "$1" "$work/$1"
}

# still <scene> <name> <width>
still() {
    ffmpeg -v error -y -i "$work/$1/$2.png" -vf "scale=$3:-1:flags=lanczos" "$images/$2.png"
}

# animation <scene> <width>
animation() {
    # GIF delays are whole hundredths of a second, so play 30 fps footage at 33.3 fps.
    ffmpeg -v error -y -framerate 100/3 -i "$work/$1/%05d.png" -filter_complex \
        "scale=$2:-1:flags=lanczos,split[a][b];[a]palettegen=max_colors=160[p];[b][p]paletteuse=dither=none:diff_mode=rectangle" \
        "$images/$1.gif"
}

cargo build --manifest-path "$root/Cargo.toml" --release --features showcase --bin showcase
for scene in banner screens gameplay chain styles tilt; do
    render "$scene"
done
still banner banner 1600
for screen in title styles game-over; do
    still screens "$screen" 480
done
animation gameplay 360
animation chain 360
mv "$images/styles.png" "$images/style-picker.png"
animation styles 360
animation tilt 360
ls -l "$images"
