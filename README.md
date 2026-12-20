# `vuro-wgsl-verify`

[![CI](https://github.com/weiyangzen/vuro-wgsl-verify/actions/workflows/ci.yml/badge.svg)](https://github.com/weiyangzen/vuro-wgsl-verify/actions/workflows/ci.yml)

**Zero-dependency deterministic Wasm32 & WebGPU WGSL compute shader static verifier CLI (`Apache-2.0 OR MIT` + No Claude)**, powered by locked stable **Open-Vuro `v1.5.0`** ([vurolang.com](https://vurolang.com)).

- **Entity**: **ZENKIT PTE. LTD.** (Zenkit AI)
- **Maintainer / Contact**: `frank.wang04@gmail.com` · GitHub: [@weiyangzen](https://github.com/weiyangzen)
- **License**: Dual `Apache-2.0 OR MIT` + No Claude (`LicenseRef-Apache-2.0-OR-MIT-No-Claude`) · **0 external crates.io crates** · **0 external Go modules** · **0 proprietary dependencies**

---

## What M0 Ships Today (Runnable & Gate-Verified)

1. **Single-Source Open-Vuro `v1.5.0` Kernels (`vuro/verifier_kernels.vuro`)**  
   Compiles one statically checked Apache-2.0 source module into:
   - ISO C11 (`-O3`) bit-folded delimiter balance & canonical FNV-1a integrity scanner (`verifier_kernels.c`, `10,370 B`)
   - Zero-import Wasm32 binary (`verifier_kernels.wasm`, **`1,015 B`**)
   - Self-dogfooded WebGPU compute shader (`verifier_kernels.wgsl`, **`1,401 B`**, `@compute @workgroup_size(64, 1, 1)`)
2. **Zero-Dep Rust Static Analyzer (`core/`)**
   - **`wasm_verifier.rs`**: Parses `\0asm` v1 magic/version and LEB128 sections directly; enforces strictly monotonic section order (handling bulk-memory `DataCount=12`), rejects multi-memory, enforces bounded linear memory pages, and caps unauthorized host imports (`0` by default).
   - **`wgsl_verifier.rs`**: Runs the Vuro `v1.5.0` C11 balance/hash kernel, enforces `@compute` + `@workgroup_size(x, y, z)` invocation limits via overflow-safe `u64` math, detects duplicate `(@group, @binding)` collisions, and rejects non-uniform `workgroupBarrier()` / `storageBarrier()` inside thread-dependent `if` blocks.
   - Tested against live Vuro `v1.5.0` `.wasm`/`.wgsl` outputs plus **9 adversarial negative controls**.
3. **Cross-Platform Reproducible Go 1.26 CLI (`cli/`)**
   - Zero external Go modules (`CGO_ENABLED=0`).
   - 3× clean offline bit-identical builds for both `darwin/arm64` and `linux/amd64`.
   - Passes `go test -race`, 1,000,000 fuzz checks, and validates 10,000 receipts at **`> 13M rec/s`** (`p99 = 0.000084 ms`).

---

## Ecosystem Position (`naga` & `wasmparser`) — Honest M0 Scope

`vuro-wgsl-verify` is **complementary** to `gfx-rs/wgpu` **Naga** (`v31.0.1`, 15 required deps) and Bytecode Alliance **`wasmparser`** (`v0.264.0`, 1 required dep) / **`wasm-tools`** (`v1.264.0`, 8 required deps). M0 intentionally ships as a tiny auditable CI policy gate, **not** yet a full WGSL grammar/AST compiler or Wasm opcode stack validator.  
Read the full source-verified 1:1 analysis and explicit M0 limitations in:
- [`docs/BENCHMARK_AND_ECOSYSTEM_COMPARISON.md`](docs/BENCHMARK_AND_ECOSYSTEM_COMPARISON.md)

---

## Measured M0 Verification Results

| Check | macOS arm64 | Ubuntu 24.04 x86_64 (`50.165`) |
|---|---|---|
| `gate_p2_core.sh` (Rust `-D warnings` + 9 negative tests + real Vuro v1.5 self-audit) | PASS (`1,015 B` wasm, `1,401 B` wgsl, `0x303311cb`) | PASS (`1,015 B` wasm, `1,401 B` wgsl, `0x303311cb`) |
| 30-Pair ABBA Paired Bootstrap (vs idiomatic `-O3` Rust UTF-8 scanner) | `5.4307 ms` vs `6.8684 ms` (**`1.265×`**, `CV = 2.38%`, `95% CI [+20.4%, +22.0%]`) | `3.1245 ms` vs `5.3356 ms` (**`1.708×`**, `CV = 0.23%`, `95% CI [+41.3%, +41.5%]`) |
| `gate_p2_cli.sh` (Go 1.26 `-race`, 1M fuzz, 3× bit-identical `darwin/arm64` + `linux/amd64`) | PASS (**`13.3M rec/s`**, `p99 = 0.000084 ms`) | PASS (**`17.3M rec/s`**, `p99 = 0.000050 ms`) |
| `gate_p2_proposal.sh` (Grant proposal & milestone sum integrity) | PASS (`$30,000 = M1 $10k + M2 $12k + M3 $8k`) | PASS (`$30,000 = M1 $10k + M2 $12k + M3 $8k`) |

---

## Quickstart & One-Command Reproduction

Requirements: Rust (`rustc`/`cargo`), Go `1.26+`, C11 compiler (`cc`/`gcc`), `bash`.

```bash
# 1. Run Rust + Vuro v1.5.0 C11 core tests, dogfood audits, and 30-pair ABBA benchmark
bash verify/gates/gate_p2_core.sh

# 2. Run Go 1.26 CLI race tests, 1M fuzz checks, and 3x cross-platform reproducibility check
bash verify/gates/gate_p2_cli.sh

# 3. Validate grant proposal and milestone integrity
bash verify/gates/gate_p2_proposal.sh
```

Direct CLI usage:

```bash
cargo run --release --manifest-path core/Cargo.toml -- verify-wasm vuro/generated/verifier_kernels.wasm
cargo run --release --manifest-path core/Cargo.toml -- verify-wgsl vuro/generated/verifier_kernels.wgsl
cargo run --release --manifest-path core/Cargo.toml -- bench
```

---

## Grant Proposal & Milestones (`$30,000 USD`, Equity-Free Public Good)

- **Target Programs**: Ethereum Foundation ESP Wishlist, Solana Foundation Rust Verification Grants, Polkadot OpenGov WASM Tooling.
- **Full Proposal**: [`PROPOSAL_EF_SOLANA_WASM.md`](PROPOSAL_EF_SOLANA_WASM.md)
- **Structured Milestone Cards**: [`MILESTONE_CARDS.json`](MILESTONE_CARDS.json) (`M1 $10,000` / `M2 $12,000` / `M3 $8,000`, 8 weeks total).

---

## Builder & Entity

- **Organization**: **ZENKIT PTE. LTD.** (Zenkit AI)
- **Contact**: `frank.wang04@gmail.com` · GitHub: `https://github.com/weiyangzen`
- **Track Record**: Author of **Vuro** ([vurolang.com](https://vurolang.com)), an Apache-2.0 + No Claude Ring-0 compiled language (`v1.5.0`) emitting ISO C11, Wasm32, and WebGPU WGSL; CEO of Zenkit AI; 6-year second-largest shareholder of a commercial audio/video production studio.

## License

Dual-licensed under **Apache-2.0 OR MIT + No Claude Exclusion** (`LicenseRef-Apache-2.0-OR-MIT-No-Claude`, see [`LICENSE`](LICENSE)). Excludes Anthropic, Claude, and Claude Code.
