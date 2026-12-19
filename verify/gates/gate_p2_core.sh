#!/usr/bin/env bash
set -euo pipefail
export PATH="/opt/homebrew/opt/rustup/bin:/opt/homebrew/bin:$HOME/.cargo/bin:$PATH"
ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
RUSTFLAGS="-D warnings" cargo test --release --manifest-path "$ROOT/core/Cargo.toml"
WASM_OUT=$(RUSTFLAGS="-D warnings" cargo run --release --quiet --manifest-path "$ROOT/core/Cargo.toml" -- verify-wasm "$ROOT/vuro/generated/verifier_kernels.wasm")
WGSL_OUT=$(RUSTFLAGS="-D warnings" cargo run --release --quiet --manifest-path "$ROOT/core/Cargo.toml" -- verify-wgsl "$ROOT/vuro/generated/verifier_kernels.wgsl")
BENCH_OUT=$(RUSTFLAGS="-D warnings" cargo run --release --quiet --manifest-path "$ROOT/core/Cargo.toml" -- bench)
echo "PASS [gate_p2_core]: wasm=$WASM_OUT wgsl=$WGSL_OUT bench=$BENCH_OUT"
