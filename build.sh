#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p build
if [[ ${1:-} == --clean ]]; then
    for volume in vitro-build32 vitro-k32; do
        if docker volume inspect "$volume" >/dev/null 2>&1; then docker volume rm "$volume"; fi
    done
fi
# Pin the Debian release used by the Live image. The full ZIP carries the tarball.
if [[ -f sources/linux/linux-source-6.1.tar.xz ]]; then
    cp sources/linux/linux-source-6.1.tar.xz build/linux-source-6.1.tar.xz
elif [[ ! -f build/linux-source-6.1.tar.xz ]]; then
    curl -fsSL --retry 3 https://snapshot.debian.org/file/5db899938ffe7aee48944aec1cc3d1ca3ee8025f -o build/source.deb
    echo 'ecb834b8952048e245f18e0db555d1808de3d42c384a9e52c98ef025eea8e194  build/source.deb' | sha256sum -c -
    dpkg-deb --fsys-tarfile build/source.deb | tar -xOf - ./usr/src/linux-source-6.1.tar.xz >build/linux-source-6.1.tar.xz.tmp
    mv build/linux-source-6.1.tar.xz.tmp build/linux-source-6.1.tar.xz
fi
echo '3a7a5ade8ba7751b3111ae0403dd6be21b97a67664ae5330e6500e745ba05e96  build/linux-source-6.1.tar.xz' | sha256sum -c -
docker build -t vitro-builder3 .
docker run --rm -v "$PWD:/work" -v vitro-k32:/k -e JOBS="${JOBS:-6}" vitro-builder3 bash -ec '
    cd /k
    if [[ ! -d linux-source-6.1 ]]; then tar -xf /work/build/linux-source-6.1.tar.xz; fi
    cd linux-source-6.1
    /work/scripts/kernel.sh
    make modules_install INSTALL_MOD_PATH=/k/export INSTALL_MOD_STRIP=1
    unlink /k/export/lib/modules/*-vitro/build 2>/dev/null || true
    unlink /k/export/lib/modules/*-vitro/source 2>/dev/null || true
'
if [[ -d sources/llama.cpp ]]; then
    if [[ ! -e build/llama ]]; then ln -s ../sources/llama.cpp build/llama; fi
    [[ build/llama -ef sources/llama.cpp ]]
else
    if [[ ! -d build/llama/.git ]]; then
        git clone --depth 1 --branch b5401 https://github.com/ggml-org/llama.cpp build/llama
    fi
    [[ $(git -C build/llama rev-parse HEAD) == bc098c3cf0aac93e57e9bda9d95e2456acf88894 ]]
fi
docker run --rm -v "$PWD:/work" -e JOBS="${JOBS:-3}" vitro-builder3 /work/scripts/engine.sh
docker run --rm --privileged -v "$PWD:/work" -v vitro-build32:/tmp/vitro-build \
    -v vitro-k32:/k:ro vitro-builder3 /work/scripts/build-inside-docker.sh
(cd output && sha256sum -c vitro-os-3.2.1-amd64.iso.sha256)
