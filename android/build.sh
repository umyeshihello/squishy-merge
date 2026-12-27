#!/usr/bin/env bash
# Build a signed, installable APK. Usage: android/build.sh [output.apk]
#
# Needs the Rust Android targets, a JDK, and an Android SDK with an NDK.
# Override ANDROID_HOME, ANDROID_NDK_HOME, KEYSTORE or KEYSTORE_PASSWORD to suit your setup.
set -euo pipefail

root="$(cd "$(dirname "$0")/.." && pwd)"
sdk="${ANDROID_HOME:-$HOME/Android/Sdk}"
keystore="${KEYSTORE:-$HOME/.android/squishy-merge.jks}"
export KEYSTORE_PASSWORD="${KEYSTORE_PASSWORD:-squishy-merge}"

min_api=26
target_api=35
version_name="$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -n 1)"
IFS=. read -r major minor patch <<< "$version_name"
version_code=$((major * 10000 + minor * 100 + patch))

tools="$(find "$sdk/build-tools" -mindepth 1 -maxdepth 1 | sort -V | tail -n 1)"
ndk="${ANDROID_NDK_HOME:-$(find "$sdk/ndk" -mindepth 1 -maxdepth 1 | sort -V | tail -n 1)}"
clang="$ndk/toolchains/llvm/prebuilt/linux-x86_64/bin"
android_jar="$sdk/platforms/android-$target_api/android.jar"

build="$root/target/apk"
output="${1:-$build/squishy-merge-$version_name.apk}"
rm -rf "$build"
mkdir -p "$build/classes" "$build/package/lib"

# build_library <rust target> <clang target> <Android ABI>
build_library() {
    local variable
    variable="CARGO_TARGET_$(tr 'a-z-' 'A-Z_' <<< "$1")"
    # 16 KB alignment is required by devices with 16 KB memory pages.
    env "${variable}_LINKER=$clang/$2$min_api-clang" \
        "${variable}_RUSTFLAGS=-C link-arg=-Wl,-z,max-page-size=16384" \
        cargo build --manifest-path "$root/Cargo.toml" --release --lib --target "$1"
    install -D "$root/target/$1/release/libsquishy_merge.so" "$build/package/lib/$3/libsquishy_merge.so"
}

echo "== Native code"
build_library aarch64-linux-android aarch64-linux-android arm64-v8a
build_library armv7-linux-androideabi armv7a-linux-androideabi armeabi-v7a
build_library x86_64-linux-android x86_64-linux-android x86_64

echo "== Java"
find "$root/android/java" -name '*.java' -print0 \
    | xargs -0 javac -Xlint:all -Werror --release 11 -classpath "$android_jar" -d "$build/classes"
find "$build/classes" -name '*.class' -print0 \
    | xargs -0 "$tools/d8" --release --lib "$android_jar" --min-api "$min_api" --output "$build/package"

echo "== Package"
"$tools/aapt2" compile --dir "$root/android/res" -o "$build/resources.zip"
"$tools/aapt2" link "$build/resources.zip" \
    -I "$android_jar" \
    --manifest "$root/android/AndroidManifest.xml" \
    --min-sdk-version "$min_api" --target-sdk-version "$target_api" \
    --version-code "$version_code" --version-name "$version_name" \
    -o "$build/unaligned.apk"
# Libraries are stored uncompressed so Android can map them straight from the APK.
(cd "$build/package" && zip -qr "$build/unaligned.apk" classes.dex && zip -qr0 "$build/unaligned.apk" lib)
"$tools/zipalign" -P 16 -f 4 "$build/unaligned.apk" "$build/aligned.apk"

if [[ ! -f "$keystore" ]]; then
    mkdir -p "$(dirname "$keystore")"
    keytool -genkeypair -keystore "$keystore" -storepass:env KEYSTORE_PASSWORD -alias release \
        -keyalg RSA -keysize 3072 -validity 10000 -dname "CN=Squishy Merge"
fi
"$tools/apksigner" sign --ks "$keystore" --ks-pass env:KEYSTORE_PASSWORD --out "$output" "$build/aligned.apk"
"$tools/apksigner" verify "$output"
echo "== Done: $output"
