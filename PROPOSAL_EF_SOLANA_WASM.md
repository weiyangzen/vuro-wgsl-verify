# Grant Proposal (M0 Runnable Prototype Included): `vuro-wgsl-verify`

**Zero-Dependency Deterministic Wasm32 & WebGPU WGSL Compute Shader Static Verifier CLI (`Apache-2.0 OR MIT`)**

- **Applicant Entity**: **ZENKIT PTE. LTD.** (Zenkit AI) · Contact: `frank.wang04@gmail.com` · GitHub: `https://github.com/weiyangzen`
- **Target Tracks**: Ethereum Foundation ESP Wishlist (`esp.ethereum.foundation/wishlist`) / Solana Foundation Rust Verification Grants (`solana.org`) / Polkadot OpenGov WASM Tooling
- **Total Request**: **\$30,000 USD** (Equity-Free Public Good · 3 Objective Milestones: M1 \$10,000 + M2 \$12,000 + M3 \$8,000)
- **License**: Dual **Apache-2.0 OR MIT** · **0 external crates.io dependencies** · **0 external Go modules** · **0 proprietary lock-in**
- **Payout Rails**: USD wire / ACH (ZENKIT PTE. LTD. — banking details supplied securely inside private grant portal form only, never committed to git).

---

## 1. Applicant Profile & Objective Track Record

I am the creator and lead architect of **Vuro** ([vurolang.com](https://vurolang.com)) — an open-source (`Apache-2.0`), zero-external-crate, Lean 4-verified high-performance compiled language (`v1.5.0`) that statically checks bounds, purity, and aliasing contracts in `< 15 ms` and emits ISO C11, Wasm32, and WebGPU WGSL from one verified source. I serve as **CEO of Zenkit AI** (**ZENKIT PTE. LTD.**), building deterministic compiler and verification infrastructure, and have served for **6 years as the second-largest shareholder of an audio/video production studio**, bringing long-term commercial graphics/GPU engineering discipline and reproducible technical documentation standards.

---

## 2. Ecosystem Problem & Why Now (1:1 Ecosystem Positioning)

Browser-based ZK provers (EF ESP WebGPU/WASM track), Solana client-side Wasm verification tooling, and Polkadot WASM runtimes increasingly execute untrusted or performance-critical compute kernels across **Wasm32** and **WebGPU WGSL**. Established tools are strong compilers/parsers (`gfx-rs/wgpu` **Naga** `v31.0.1` has 15 required normal crates; Bytecode Alliance **`wasm-tools`** `v1.264.0` has 8 required + 29 optional normal crates; **`wasmparser`** `v0.264.0` has 1 required crate). `vuro-wgsl-verify` complements them as a **zero-dependency, paired Wasm32 + WGSL deterministic CI policy gate** with auditable source and canonical JSON receipts. See [`docs/BENCHMARK_AND_ECOSYSTEM_COMPARISON.md`](docs/BENCHMARK_AND_ECOSYSTEM_COMPARISON.md) for the exact 1:1 capability matrix and honest M0 limitations.

## 3. Working M0 Prototype (Already Runnable Today — Not Slides)

This repository already ships a working, zero-dependency M0 implementation powered by locked stable **Open-Vuro v1.5.0**:

1. **Single-Source Open-Vuro v1.5.0 Kernels (`vuro/verifier_kernels.vuro`)**: Emits ISO C11 (`-O3`), **`1,015 B` Wasm32**, `.d.ts`, `VRB2`, and a **`1,401 B` WebGPU `.wgsl` compute shader** (self-dogfooded by our own verifier!).
2. **Wasm32 Binary Section, Import & Memory Determinism Auditor (`core/src/wasm_verifier.rs`)**: Parses `\0asm` v1 binaries and LEB128 sections directly, enforcing strictly monotonic section order, zero unauthorized host imports, and bounded 64 KiB linear memory pages.
3. **WGSL Compute Static Verifier (`core/src/wgsl_verifier.rs`)**: Validates `@compute`, `@workgroup_size(x,y,z)` bounds (`<= 256` default WebGPU guarantee), duplicate `(@group, @binding)` collisions, and non-uniform `workgroupBarrier()` inside thread-dependent `if` branches.
4. **Reproducible Multi-Platform Go 1.26 CLI (`cli/`)**: Builds **3× bit-identical offline** for `darwin/arm64` and `linux/amd64` (`CGO_ENABLED=0`), passes `go test -race`, validates 10,000 milestone receipts at `> 10M rec/s`, and passes 1,000,000 fuzz checks.
5. **Reproducible 30-Pair ABBA Benchmark**: Runs 30 alternating pairs with 10,000-resample paired bootstrap proving deterministic speedup over a standard heap-allocating UTF-8 Rust scanner (`95% CI low > 0`).

## 4. Objective Milestone Schedule (`MILESTONE_CARDS.json`)

| Milestone | Scope | Verification Oracle | Payable |
|---|---|---|---:|
| **M1** (3 wks) | Full Wasm Core 2.0 determinism & WGSL CFG barrier/uniformity passes | `bash verify/gates/gate_p2_core.sh` + public green CI | \$10,000 |
| **M2** (3 wks) | 30-pair ABBA comparison vs `naga`/`wasm-tools`, 1M fuzz corpus & regressions | `bash verify/gates/gate_p2_cli.sh` + raw benchmark CSVs | \$12,000 |
| **M3** (2 wks) | 3× reproducible cross-platform releases, SBOM & 2–3 downstream integration PRs (honestly tracked as `proposed` vs `merged`) | `bash verify/gates/gate_p2_proposal.sh && gate_stack_all.sh` | \$8,000 |
