#!/bin/bash
# Keep the host out of the transaction. No writable host mounts or external network.
set -euo pipefail
cd "$(dirname "$0")/../.."
docker run --rm --network none --entrypoint bash -e VITRO_TEST_FIXTURE=yes \
    -v "$PWD/tests/updates:/test:ro" -v "$PWD/overlay:/overlay:ro" \
    "${1:-vitro32-remaster}" /test/fixture.sh
