#!/usr/bin/env bash
# Regenerates this package from backend/openapi/simian.yaml (ADR 0029, C-M3).
# Pinned openapi-generator-cli 7.17.0, jar checksum-verified, cached in tool/.cache/.
# Needs java, curl, shasum and dart on PATH. Re-running leaves `git diff` empty.
set -euo pipefail

VERSION=7.17.0
SHA256=25d6bd8273dd2be99979d544b62ea43f0ce1975f1aa582678b5093d1e7fcfce8
URL="https://repo1.maven.org/maven2/org/openapitools/openapi-generator-cli/${VERSION}/openapi-generator-cli-${VERSION}.jar"

pkg="$(cd "$(dirname "$0")/.." && pwd)"
spec="$pkg/../../../backend/openapi/simian.yaml"
cache="$pkg/tool/.cache"
jar="$cache/openapi-generator-cli-${VERSION}.jar"

verify() { [ "$(shasum -a 256 "$jar" | cut -d' ' -f1)" = "$SHA256" ]; }

mkdir -p "$cache"
if [ ! -f "$jar" ] || ! verify; then
  # --retry covers HTTP 408/429/5xx and honours Retry-After; CI hit transient 429s from Maven Central.
  curl -fsSL --retry 5 --retry-max-time 180 -o "$jar" "$URL"
  verify || { echo "checksum mismatch for $jar" >&2; rm -f "$jar"; exit 1; }
fi

cd "$pkg"
# Start from a clean tree so files of removed schemas or operations do not linger.
rm -rf lib doc
java -jar "$jar" generate \
  -i "$spec" \
  -g dart-dio \
  -o "$pkg" \
  --global-property=modelTests=false,apiTests=false \
  --additional-properties=pubName=simian_api,pubVersion=0.1.0,serializationLibrary=built_value,enumUnknownDefaultCase=true,nullSafe=true

dart pub get
dart run build_runner build --delete-conflicting-outputs
