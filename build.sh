#!/bin/bash
# VitroOS 1.0 — One-command reproducible ISO build script
# Usage: ./build.sh [--clean]
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "$0")" && pwd)"
cd "$SCRIPT_DIR"

chmod +x scripts/build-inside-docker.sh

if [ "${1:-}" = "--clean" ]; then
    echo ">>> Removing cached build volume (vitro-build-cache)..."
    docker volume rm -f vitro-build-cache >/dev/null 2>&1 || true
fi

echo ">>> Building Docker builder image (vitro-builder)..."
docker build -t vitro-builder .

echo ">>> Building VitroOS 1.0 ISO inside isolated container..."
docker run --rm --privileged \
    -v "$SCRIPT_DIR:/work" \
    -v vitro-build-cache:/tmp/vitro-build \
    vitro-builder \
    /work/scripts/build-inside-docker.sh

echo ""
echo ">>> Build finished! ISO location:"
ls -lh "$SCRIPT_DIR/output/vitro-os-2.2-amd64.iso"
