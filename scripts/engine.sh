#!/bin/bash
set -euo pipefail
cd /work/build
for variant in portable avx2; do
    flags=OFF
    if [[ $variant == avx2 ]]; then flags=ON; fi
    cmake -S llama -B "obj-$variant" -DCMAKE_BUILD_TYPE=Release -DBUILD_SHARED_LIBS=OFF \
       -DGGML_NATIVE=OFF -DGGML_AVX=$flags -DGGML_AVX2=$flags -DGGML_SSE42=$flags \
       -DGGML_FMA=$flags -DGGML_F16C=$flags -DGGML_BMI2=$flags -DLLAMA_CURL=OFF
    cmake --build "obj-$variant" --target llama-cli -j"${JOBS:-3}"
    install -s "obj-$variant/bin/llama-cli" "llama-$variant"
done
