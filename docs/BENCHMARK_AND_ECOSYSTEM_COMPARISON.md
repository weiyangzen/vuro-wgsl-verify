# Ecosystem 1:1 Learn & Architecture Comparison (`naga` · `wasmparser` · `wasm-tools` vs `vuro-wgsl-verify` M0)

> This document records a factual, source-grounded 1:1 comparison between `vuro-wgsl-verify` (M0) and the established Rust ecosystems (`gfx-rs/wgpu` **Naga** and Bytecode Alliance **`wasmparser` / `wasm-tools`**). All dependency counts and crate metadata were queried directly from `crates.io` on 2026-12-19; we explicitly document what M0 does **and does not** cover yet.

---

## 1. Real `crates.io` Footprint Comparison (2026-12-19)

| Tool / Crate | Latest Stable Version | License | MSRV | Compressed Crate Size | Required Normal Crates | Optional Normal Crates | Core Purpose |
|---|---:|---|---|---:|---:|---:|---|
| **`naga`** (`gfx-rs/wgpu`) | `31.0.1` | `MIT OR Apache-2.0` | `1.87` | `922,521 B` (`901 KiB`) | **15** (`arrayvec`, `bit-set`, `bitflags`, `cfg-if`, `codespan-reporting`, `half`, `hashbrown`, `indexmap`, `libm`, `log`, `naga-types`, `num-traits`, `once_cell`, `rustc-hash`, `thiserror`) | **6** (`arbitrary`, `petgraph`, `pp-rs`, `serde`, `spirv`, `unicode-ident`) | Full multi-frontend/multi-backend shader compiler & IR validator (`WGSL`/`SPIR-V`/`GLSL` → `MSL`/`HLSL`/`SPIR-V`/`GLSL`/`WGSL`) |
| **`wasmparser`** (Bytecode Alliance) | `0.264.0` | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | `1.88.0` | `301,927 B` (`295 KiB`) | **1** (`bitflags`) | **4** (`hashbrown`, `indexmap`, `semver`, `serde`) | Streaming event-driven WebAssembly binary parser & full Core + Component Model validator |
| **`wasm-tools`** (Bytecode Alliance) | `1.264.0` | `Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT` | `1.88.0` | `754,858 B` (`737 KiB`) | **8** (`anyhow`, `clap`, `env_logger`, `log`, `termcolor`, `wasmparser`, `wasmprinter`, `wat`) | **29** (`addr2line`, `gimli`, `rayon`, `regex`, `serde`, …) | Full CLI suite (`validate`, `print`, `smith`, `compose`, `mutate`, `parse`, …) |
| **`vuro-wgsl-verify` (M0)** | `0.1.0-m0` | `Apache-2.0 OR MIT` | `1.85+` / Go `1.26` | `< 15 KiB` source core | **0** external Rust crates · **0** external Go modules | **0** | Minimal, zero-supply-chain deterministic policy gate combining Wasm32 host-import/memory policy + WGSL compute policy in one CLI |

---

## 2. What Each Tool Actually Checks (Honest Capability Matrix)

| Check / Capability | `naga` (`31.0.1`) | `wasmparser` (`0.264.0`) | `vuro-wgsl-verify` **M0 (Today)** | Planned **M1–M2** |
|---|---:|---:|---:|---:|
| Full WGSL grammar / AST / type-checking | YES | N/A | **NO** (lexical delimiter balance via Vuro v1.5 C11 + attribute parser) | M1: Full WGSL parser & IR |
| WGSL cross-backend codegen (`SPIR-V`/`MSL`/`HLSL`) | YES | N/A | **NO** (out of scope — use `naga` for translation) | Out of scope (complementary) |
| `@compute` + `@workgroup_size(x,y,z)` bounds (`<= max`) | YES | N/A | **YES** (Vuro v1.5 C11 `check_workgroup_dims`, overflow-safe `u64` product) | M1: Pipeline-overridable constants |
| Duplicate `(@group, @binding)` collision rejection | YES | N/A | **YES** | M1: Struct layout & address-space checks |
| Full W3C WGSL CFG uniformity analysis (`workgroupBarrier()`) | YES (expression dependency graph) | N/A | **PARTIAL** (rejects `workgroupBarrier()`/`storageBarrier()` inside `if` blocks touching `lid`/`gid`/`v_tid`/`v_gidx`; does **not** yet track indirect tainted locals or loops) | M1: Full CFG taint/uniformity graph |
| Full Wasm Core 2.0 opcode & stack type validation | N/A | YES | **NO** (validates header, LEB128 bounds, section order, import count, memory limits, start section) | M1: Opcode determinism & stack validator |
| Built-in **zero-host-import** & **memory page cap** policy gate | N/A | Requires wrapper code | **YES** (single CLI flag / policy call, rejects multi-memory & oversized linear memory) | M1: Allowlist policies (e.g., WASI subset) |
| Unified **Wasm32 + WGSL** CI receipt & 3× bit-identical Go CLI | NO | NO | **YES** (`darwin/arm64` & `linux/amd64`, `CGO_ENABLED=0`, `go test -race`, 1M fuzz) | M3: SBOM + downstream integration PRs |

---

## 3. Why `vuro-wgsl-verify` Exists (Not Reinventing `naga` or `wasmparser`)

`vuro-wgsl-verify` does **not** claim to replace `naga` as a shader compiler or `wasmparser` as a spec-complete WebAssembly parser. Its real niche is **strict zero-dependency determinism & policy gating** for CI pipelines, browser ZK provers, and constrained verification environments:

1. **Zero Supply-Chain Surface**: `0` external crates.io packages and `0` external Go modules — every byte of the verifier is auditable in one sitting by a security reviewer.
2. **Paired Wasm32 + WGSL Policy Gate**: Prover/client-verification repos (EF ESP, Solana, Polkadot) commonly ship *both* a `.wasm` host wrapper and `.wgsl` compute kernels. M0 checks both in a single deterministic pass and emits canonical JSON/FNV-1a receipts.
3. **Self-Dogfooded Vuro `v1.5.0` Kernels**: `verifier_kernels.vuro` emits ISO C11 (`-O3`), Wasm32 (`1,015 B`), and WebGPU WGSL (`1,401 B`) from one formally checked source file (`Apache-2.0`).
4. **Honest M1–M2 Differentiation**: In M1, we upgrade M0's lexical barrier check into a full CFG uniformity pass and add Wasm opcode determinism checks (e.g., rejecting non-deterministic float NaN canonicalization pitfalls or unauthorized host imports); in M2, we run **differential fuzzing against `naga` and `wasm-tools` as reference oracles** rather than competing on unsupported speculation.

---

## 4. Measured M0 Benchmarks (Reproducible via `verify/gates/`)

- **30-Pair ABBA Paired Bootstrap** (`core/`, `263,388 B` WGSL corpus, 10,000 resamples):
  - **macOS `arm64`**: `5.4307 ms` median (Vuro `v1.5.0` C11 `-O3`) vs `6.8684 ms` (idiomatic Rust `-O3` UTF-8 scanner) — **`1.265×` speedup**, `CV = 2.38%`, `95% CI = [+20.40%, +22.00%]`, FNV-1a hash `0x303311cb`.
  - **Ubuntu 24.04 `x86_64`**: `3.1245 ms` median vs `5.3356 ms` — **`1.708×` speedup**, `CV = 0.23%`, `95% CI = [+41.30%, +41.47%]`, exact same FNV-1a hash `0x303311cb`.
  - *Note*: This benchmarks Vuro `v1.5.0` C11 codegen against an idiomatic heap-allocating Rust UTF-8 baseline — **not** against `naga` or `wasmparser` (scheduled honestly for M2).
- **Go 1.26 Zero-Dep Receipt CLI** (`cli/`):
  - 3× clean offline bit-identical builds on `darwin/arm64` and `linux/amd64` (`CGO_ENABLED=0`).
  - `go test -race`: PASS · `1,000,000` fuzz checks: `0` errors · `10,000` receipt validation: **`13.3M rec/s` (`p99 = 0.000084 ms`) on macOS `arm64`** and **`17.3M rec/s` (`p99 = 0.000050 ms`) on Ubuntu `x86_64`**.
