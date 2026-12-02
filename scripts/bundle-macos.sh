#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")/.."

if [[ "$(uname -s)" != Darwin ]]; then
    printf '%s\n' 'O pacote do Órbita requer macOS.' >&2
    exit 1
fi

build_dir="$PWD/target"
app="$build_dir/macos/Orbita.app"
identity="${ORBITA_CODESIGN_IDENTITY:-}"
fingerprint=""
if [[ -n "$identity" ]]; then
    fingerprint="$(/usr/bin/security find-identity -v -p codesigning | /usr/bin/awk -v wanted="$identity" '
        $2 ~ /^[a-fA-F0-9]+$/ && length($2) == 40 {
            name = $0
            sub(/^[^"]*"/, "", name)
            sub(/"[^"]*$/, "", name)
            if (toupper(wanted) == toupper($2) || name == wanted) print toupper($2)
        }
    ')"
    if [[ ! "$fingerprint" =~ ^[0-9A-F]{40}$ ]]; then
        printf '%s\n' 'A identidade informada deve identificar exatamente um certificado válido no Chaves.' >&2
        exit 1
    fi
elif [[ "${ORBITA_ALLOW_ADHOC:-}" != 1 ]]; then
    printf '%s\n' 'Defina ORBITA_CODESIGN_IDENTITY para uso diário ou ORBITA_ALLOW_ADHOC=1 para diagnóstico.' >&2
    exit 1
fi

cargo build --locked --target-dir "$build_dir"
mkdir -p "$build_dir/macos"
stage="$(mktemp -d "$build_dir/macos/.orbita.XXXXXX")"
trap 'rm -rf "$stage"' EXIT
bundle="$stage/Orbita.app"

mkdir -p "$bundle/Contents/MacOS" "$bundle/Contents/Resources"
cp "$build_dir/debug/orbita" "$bundle/Contents/MacOS/orbita"
cp packaging/Info.plist "$bundle/Contents/Info.plist"
iconset="$stage/Orbita.iconset"
mkdir "$iconset"
for points in 16 32 128 256 512; do
    /usr/bin/sips -z "$points" "$points" assets/brand/orbita.png \
        --out "$iconset/icon_${points}x${points}.png" >/dev/null
    retina=$((points * 2))
    /usr/bin/sips -z "$retina" "$retina" assets/brand/orbita.png \
        --out "$iconset/icon_${points}x${points}@2x.png" >/dev/null
done
/usr/bin/iconutil -c icns "$iconset" -o "$bundle/Contents/Resources/Orbita.icns"
/usr/bin/plutil -lint "$bundle/Contents/Info.plist"
if [[ -n "$fingerprint" ]]; then
    bundle_id="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "$bundle/Contents/Info.plist")"
    requirement="identifier \"$bundle_id\" and certificate leaf = H\"$fingerprint\""
    /usr/bin/codesign --force --timestamp=none --sign "$fingerprint" -r "=designated => $requirement" "$bundle"
else
    /usr/bin/codesign --force --sign - "$bundle"
fi
/usr/bin/codesign --verify --strict "$bundle"

if [[ -e "$app" ]]; then
    mv "$app" "$stage/previous.app"
fi
if ! mv "$bundle" "$app"; then
    if [[ -e "$stage/previous.app" ]]; then
        mv "$stage/previous.app" "$app"
    fi
    exit 1
fi

printf 'Pacote do Órbita: %s\n' "$app"
