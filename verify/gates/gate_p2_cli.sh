#!/usr/bin/env bash
set -euo pipefail
export PATH="/opt/homebrew/bin:/usr/local/go/bin:$HOME/go/bin:$PATH"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
cd "$ROOT/cli"
go test -race -count=1 ./... >/dev/null

hash256() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | awk '{print $1}'
  else
    shasum -a 256 "$1" | awk '{print $1}'
  fi
}

TMP=$(mktemp -d /tmp/p2_repro_XXXXXX)
trap 'rm -rf "$TMP"' EXIT
for pair in "darwin arm64" "linux amd64"; do
  read -r os arch <<< "$pair"
  for job in 1 2 3; do
    GOPROXY=off GOCACHE="$TMP/c_${os}_${arch}_${job}" CGO_ENABLED=0 GOOS="$os" GOARCH="$arch" \
      go build -trimpath -buildvcs=false -ldflags="-s -w -buildid=" -o "$TMP/cli_${os}_${arch}_${job}" .
  done
  h1=$(hash256 "$TMP/cli_${os}_${arch}_1")
  h2=$(hash256 "$TMP/cli_${os}_${arch}_2")
  h3=$(hash256 "$TMP/cli_${os}_${arch}_3")
  if [ "$h1" != "$h2" ] || [ "$h2" != "$h3" ]; then
    echo "ERROR [gate_p2_cli]: non-reproducible build on ${os}/${arch}" >&2
    exit 1
  fi
done

HOST_OS="$(uname -s | tr '[:upper:]' '[:lower:]')"
HOST_ARCH="$(uname -m)"
case "$HOST_ARCH" in
  x86_64) HOST_ARCH="amd64" ;;
  aarch64|arm64) HOST_ARCH="arm64" ;;
esac
HOST_BIN="$TMP/cli_${HOST_OS}_${HOST_ARCH}_1"
WOUT=$("$HOST_BIN" check-wasm "$ROOT/vuro/generated/verifier_kernels.wasm")
ROUT=$("$HOST_BIN")
echo "PASS [gate_p2_cli]: wasm_cli=$WOUT receipts=$ROUT (3x reproducible darwin/arm64 + linux/amd64 bit-identical)"
