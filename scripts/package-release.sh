# Package Battlemap Studio for distribution (Linux / macOS / Git Bash on Windows)

set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"

cargo build --release -p battlemap-studio

OUT="$ROOT/dist/battlemap-studio"
rm -rf "$OUT"
mkdir -p "$OUT/assets"
cp -r "$ROOT/assets/placeholders" "$OUT/assets/"
cp -r "$ROOT/assets/test-pack" "$OUT/assets/"
cp -r "$ROOT/assets/third-party" "$OUT/assets/"
cp "$ROOT/target/release/battlemap-studio" "$OUT/" 2>/dev/null || cp "$ROOT/target/release/battlemap-studio.exe" "$OUT/"

cd "$ROOT/dist"
zip -r battlemap-studio-portable.zip battlemap-studio
echo "Created dist/battlemap-studio-portable.zip"
echo "Run: dist/battlemap-studio/battlemap-studio (or .exe on Windows)"
