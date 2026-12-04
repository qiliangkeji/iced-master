#!/usr/bin/env bash
# Builds the Android demo APK.
#
# Usage:
#   ./build-apk.sh                       # debug, universal (arm64-v8a + x86_64)
#   ./build-apk.sh release               # release, universal
#   ./build-apk.sh release arm64-v8a     # release, only the given ABI(s)
#   ABIS="x86_64" ./build-apk.sh         # same, through the environment
#
# Supported ABIs: arm64-v8a (phones), x86_64 (emulators), armeabi-v7a.
# A phone is `arm64-v8a`; an x86_64-only APK fails to install on it with
# INSTALL_FAILED_NO_MATCHING_ABIS, which is why both are bundled by default.
set -euo pipefail

DEMO_DIR="$(cd "$(dirname "$0")" && pwd)"
ICED_DIR="$(cd "$DEMO_DIR/../.." && pwd)"

PROFILE="debug"
CARGO_PROFILE_FLAG=()
if [[ "${1:-}" == "release" || "${1:-}" == "debug" ]]; then
    if [[ "$1" == "release" ]]; then
        PROFILE="release"
        CARGO_PROFILE_FLAG=(--release)
    fi
    shift
fi

ABIS="${*:-${ABIS:-arm64-v8a x86_64}}"

# `ld.lld` (shipped with the Android NDK) cannot open paths that contain
# non-ASCII characters on Windows. Keep all build artifacts in an ASCII-only
# directory so the linker never sees the workspace path.
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-D:/iced-android-target}"

SDK="${ANDROID_SDK:-D:/Users/zegei/android/Sdk}"
NDK="${ANDROID_NDK_HOME:-$SDK/ndk/27.0.12077973}"
BUILD_TOOLS="$SDK/build-tools/34.0.0"
ANDROID_JAR="$SDK/platforms/android-34/android.jar"
TOOLCHAIN="$NDK/toolchains/llvm/prebuilt/windows-x86_64/bin"

API_LEVEL="26"
LIB_NAME="android_demo"

OUT_DIR="$DEMO_DIR/android/out"
mkdir -p "$OUT_DIR"

APK_UNSIGNED="$OUT_DIR/base-unsigned.apk"
APK_ALIGNED="$OUT_DIR/base-aligned.apk"
APK_SIGNED="$OUT_DIR/iced-demo.apk"

export NO_PROXY='*'
export no_proxy='*'

# Use the USTC mirror for this build; the user-level rsproxy mirror is not
# reachable from this machine.
CARGO_REGISTRY_ARGS=(
    --config 'source.rsproxy-sparse.registry="sparse+https://mirrors.ustc.edu.cn/crates.io-index/"'
)

triple_for_abi() {
    case "$1" in
        arm64-v8a) echo "aarch64-linux-android" ;;
        armeabi-v7a) echo "armv7-linux-androideabi" ;;
        x86_64) echo "x86_64-linux-android" ;;
        *)
            echo "error: unsupported ABI '$1' (use arm64-v8a, armeabi-v7a or x86_64)" >&2
            exit 1
            ;;
    esac
}

# Linker / C toolchain for one Android target. Cargo reads the environment
# variables named after the target, so they have to be set per target.
configure_toolchain() {
    local triple="$1"
    local suffix="${triple^^}"
    suffix="${suffix//-/_}"
    local underscored="${triple//-/_}"

    export "CARGO_TARGET_${suffix}_LINKER=$TOOLCHAIN/clang.exe"
    export "CARGO_TARGET_${suffix}_RUSTFLAGS=-C link-arg=--target=$triple$API_LEVEL"
    export "CC_${underscored}=$TOOLCHAIN/clang.exe"
    export "CXX_${underscored}=$TOOLCHAIN/clang++.exe"
    export "AR_${underscored}=$TOOLCHAIN/llvm-ar.exe"
    export "CFLAGS_${underscored}=--target=$triple$API_LEVEL"
    export "CXXFLAGS_${underscored}=--target=$triple$API_LEVEL"
}

LIBS=()

for ABI in $ABIS; do
    TARGET_TRIPLE="$(triple_for_abi "$ABI")"

    if ! rustup target list --installed | grep -qx "$TARGET_TRIPLE"; then
        echo "error: missing Rust target. Run: rustup target add $TARGET_TRIPLE" >&2
        exit 1
    fi

    configure_toolchain "$TARGET_TRIPLE"

    echo "==> Building Rust library ($PROFILE) for $TARGET_TRIPLE ($ABI)"
    (
        cd "$ICED_DIR"
        cargo "${CARGO_REGISTRY_ARGS[@]}" build -p android-demo \
            --target "$TARGET_TRIPLE" "${CARGO_PROFILE_FLAG[@]}"
    )

    LIB_PATH="$CARGO_TARGET_DIR/$TARGET_TRIPLE/$PROFILE/lib$LIB_NAME.so"
    if [[ ! -f "$LIB_PATH" ]]; then
        echo "error: Rust library not found at $LIB_PATH" >&2
        exit 1
    fi

    LIBS+=("$ABI=$LIB_PATH")
done

echo "==> Compiling Android resources"
"$BUILD_TOOLS/aapt2.exe" link \
    -o "$APK_UNSIGNED" \
    -I "$ANDROID_JAR" \
    --manifest "$DEMO_DIR/android/AndroidManifest.xml" \
    --min-sdk-version "$API_LEVEL" \
    --target-sdk-version "34" \
    --version-code "1" \
    --version-name "1.0"

JAVA_DIR="$DEMO_DIR/android/java"

# `javac` on Windows reads its argument files with the ANSI code page, and the
# workspace path contains non-ASCII characters. Copy the sources to an
# ASCII-only directory before compiling, exactly like `CARGO_TARGET_DIR`.
JAVA_WORK="$CARGO_TARGET_DIR/android-demo-java"
CLASSES_DIR="$JAVA_WORK/classes"
DEX_FILE="$JAVA_WORK/classes.dex"

if [[ -d "$JAVA_DIR" ]]; then
    echo "==> Compiling Java sources"
    rm -rf "$JAVA_WORK"
    mkdir -p "$CLASSES_DIR" "$JAVA_WORK/src"

    cp -R "$JAVA_DIR/." "$JAVA_WORK/src/"

    find "$JAVA_WORK/src" -name '*.java' > "$JAVA_WORK/sources.txt"

    javac -encoding UTF-8 -source 8 -target 8 \
        -classpath "$ANDROID_JAR" \
        -d "$CLASSES_DIR" \
        @"$JAVA_WORK/sources.txt"

    echo "==> Dexing"
    find "$CLASSES_DIR" -name '*.class' -print0 | xargs -0 \
        java -cp "$BUILD_TOOLS/lib/d8.jar" com.android.tools.r8.D8 \
        --release --min-api "$API_LEVEL" --lib "$ANDROID_JAR" --output "$JAVA_WORK"
fi

echo "==> Adding native libraries"
python - "$APK_UNSIGNED" "${LIBS[@]}" "$DEX_FILE" <<'PY'
import os
import sys
import zipfile

apk_path, *entries = sys.argv[1:]

libs = []
dex = None

for entry in entries:
    if entry.endswith(".dex"):
        dex = entry
    elif "=" in entry:
        abi, path = entry.split("=", 1)
        libs.append((abi, path))

with zipfile.ZipFile(apk_path, "a", compression=zipfile.ZIP_DEFLATED) as apk:
    for abi, path in libs:
        apk.write(path, f"lib/{abi}/libandroid_demo.so")
        print(f"    {abi}: {path}")

    if dex and os.path.exists(dex):
        # Dex files must stay uncompressed and 4-byte aligned so that Android
        # can map them directly instead of extracting a copy on install.
        apk.write(dex, "classes.dex", compress_type=zipfile.ZIP_STORED)
        print(f"    dex: {dex}")
PY

echo "==> Aligning"
"$BUILD_TOOLS/zipalign.exe" -f 4 "$APK_UNSIGNED" "$APK_ALIGNED"

echo "==> Signing"
java -jar "$BUILD_TOOLS/lib/apksigner.jar" sign \
    --ks "$HOME/.android/debug.keystore" \
    --ks-pass pass:android \
    --key-pass pass:android \
    --ks-key-alias androiddebugkey \
    --out "$APK_SIGNED" \
    "$APK_ALIGNED"

echo
echo "ABIs: $ABIS"
echo "APK: $APK_SIGNED"
