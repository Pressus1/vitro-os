#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p build
if [[ ${1:-} == --clean ]]; then
    for volume in vitro-build3 vitro-k3; do
        if docker volume inspect "$volume" >/dev/null 2>&1; then docker volume rm "$volume"; fi
    done
fi
docker build -t vitro-builder3 .
docker run --rm -v "$PWD:/work" -v vitro-k3:/k -e JOBS="${JOBS:-6}" vitro-builder3 bash -ec '
    cd /k
    if [[ ! -d linux-source-6.1 ]]; then tar -xf /usr/src/linux-source-6.1.tar.xz; fi
    cd linux-source-6.1
    /work/scripts/kernel.sh
    make modules_install INSTALL_MOD_PATH=/k/export INSTALL_MOD_STRIP=1
    unlink /k/export/lib/modules/*-vitro/build 2>/dev/null || true
    unlink /k/export/lib/modules/*-vitro/source 2>/dev/null || true
'
if [[ ! -d build/llama/.git ]]; then
    git clone --depth 1 --branch b5401 https://github.com/ggml-org/llama.cpp build/llama
fi
[[ $(git -C build/llama rev-parse HEAD) == bc098c3cf0aac93e57e9bda9d95e2456acf88894 ]]
docker run --rm -v "$PWD:/work" -e JOBS="${JOBS:-3}" vitro-builder3 /work/scripts/engine.sh
docker run --rm --privileged -v "$PWD:/work" -v vitro-build3:/tmp/vitro-build \
    -v vitro-k3:/k:ro vitro-builder3 /work/scripts/build-inside-docker.sh
(cd output && sha256sum -c vitro-os-3.0-amd64.iso.sha256)
