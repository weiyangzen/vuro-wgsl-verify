use std::env;
use std::fs;
use std::path::PathBuf;
use std::time::Instant;
use vuro_wgsl_verify_core::wasm_verifier::verify_wasm32_binary;
use vuro_wgsl_verify_core::wgsl_verifier::{verify_wgsl_compute, vuro_scan_hash};

/// Standard heap-allocating UTF-8 Rust baseline delimiter scanner for paired ABBA benchmarking.
fn baseline_rust_scan(raw: &[u8], seed: u32) -> u32 {
    let owned = String::from_utf8_lossy(raw).into_owned();
    let mut stack: Vec<char> = Vec::new();
    let mut h: u32 = seed ^ 0x811C_9DC5;
    for ch in owned.chars() {
        match ch {
            '{' | '(' | '[' => stack.push(ch),
            '}' => if stack.pop() != Some('{') { return 0; },
            ')' => if stack.pop() != Some('(') { return 0; },
            ']' => if stack.pop() != Some('[') { return 0; },
            _ => {}
        }
        h = (h ^ ((ch as u32) & 0xFF)).wrapping_mul(0x0100_0193);
    }
    if !stack.is_empty() { return 0; }
    h | 1
}

fn run_bench() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let wgsl = fs::read_to_string(root.join("vuro/generated/verifier_kernels.wgsl")).expect("read wgsl");
    let mut corpus = Vec::with_capacity(262_144);
    while corpus.len() < 262_144 {
        corpus.extend_from_slice(wgsl.as_bytes());
    }
    let hb = baseline_rust_scan(&corpus, 2026);
    let hc = vuro_scan_hash(&corpus, 2026);
    assert_ne!(hb, 0);
    assert_eq!(hb, hc, "Vuro v1.5 C11 != Rust baseline hash!");

    for _ in 0..3 {
        assert_eq!(baseline_rust_scan(&corpus, 1), vuro_scan_hash(&corpus, 1));
    }
    let mut base_ms = Vec::with_capacity(30);
    let mut cand_ms = Vec::with_capacity(30);
    let iters = 16u32;
    for p in 0..30u32 {
        if (p & 1) == 0 {
            let t0 = Instant::now();
            let mut a = 0u32; for k in 0..iters { a ^= baseline_rust_scan(&corpus, k); }
            let bt = t0.elapsed().as_secs_f64() * 1000.0;
            let t1 = Instant::now();
            let mut b = 0u32; for k in 0..iters { b ^= vuro_scan_hash(&corpus, k); }
            let ct = t1.elapsed().as_secs_f64() * 1000.0;
            assert_eq!(a, b);
            base_ms.push(bt); cand_ms.push(ct);
        } else {
            let t1 = Instant::now();
            let mut b = 0u32; for k in 0..iters { b ^= vuro_scan_hash(&corpus, k); }
            let ct = t1.elapsed().as_secs_f64() * 1000.0;
            let t0 = Instant::now();
            let mut a = 0u32; for k in 0..iters { a ^= baseline_rust_scan(&corpus, k); }
            let bt = t0.elapsed().as_secs_f64() * 1000.0;
            assert_eq!(a, b);
            base_ms.push(bt); cand_ms.push(ct);
        }
    }
    // 10,000-resample paired bootstrap in pure Rust (zero external dependencies)
    let diffs: Vec<f64> = base_ms.iter().zip(&cand_ms).map(|(b, c)| (b - c) / b).collect();
    let mut means = Vec::with_capacity(10_000);
    let mut rng: u64 = 2026_1219_0002;
    for _ in 0..10_000 {
        let mut s = 0.0;
        for _ in 0..30 {
            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            s += diffs[((rng >> 33) as usize) % 30];
        }
        means.push(s / 30.0);
    }
    means.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let ci_lo = means[250];
    let ci_hi = means[9750];

    let c_mean: f64 = cand_ms.iter().sum::<f64>() / 30.0;
    let c_var: f64 = cand_ms.iter().map(|x| (x - c_mean).powi(2)).sum::<f64>() / 29.0;
    let cv = c_var.sqrt() / c_mean;
    let mut bs = base_ms.clone(); bs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let mut cs = cand_ms.clone(); cs.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let speedup = bs[15] / cs[15];
    assert!(cv <= 0.05, "high variance CV={cv}");
    assert!(ci_lo > 0.0, "bootstrap CI low <= 0: {ci_lo}");

    println!(
        "{{\"tool\":\"vuro_wgsl_verify_core\",\"vuro_version\":\"1.5.0\",\"corpus_bytes\":{},\"pairs\":30,\"baseline_median_ms\":{:.4},\"candidate_median_ms\":{:.4},\"speedup\":{:.3},\"candidate_cv\":{:.4},\"ci95_low\":{:.4},\"ci95_high\":{:.4}}}",
        corpus.len(), bs[15], cs[15], speedup, cv, ci_lo, ci_hi
    );
}

fn main() {
    let args: Vec<String> = env::args().collect();
    match args.get(1).map(|s| s.as_str()) {
        Some("bench") => run_bench(),
        Some("verify-wasm") if args.len() >= 3 => {
            let raw = fs::read(&args[2]).expect("read wasm");
            let r = verify_wasm32_binary(&raw, 0, 256).expect("wasm verification failed");
            println!("{{\"status\":\"ok\",\"bytes\":{},\"sections\":{},\"imports\":{},\"exports\":{},\"init_pages\":{}}}",
                r.bytes, r.section_count, r.import_count, r.export_count, r.initial_memory_pages);
        }
        Some("verify-wgsl") if args.len() >= 3 => {
            let raw = fs::read_to_string(&args[2]).expect("read wgsl");
            let r = verify_wgsl_compute(&raw, 256).expect("wgsl verification failed");
            println!("{{\"status\":\"ok\",\"bytes\":{},\"entries\":{},\"bindings\":{},\"barriers\":{},\"vuro_hash\":\"0x{:08x}\"}}",
                r.bytes, r.compute_entries, r.bindings.len(), r.barrier_count, r.vuro_integrity_hash);
        }
        _ => {
            eprintln!("Usage: vuro_wgsl_verify_core bench | verify-wasm <file.wasm> | verify-wgsl <file.wgsl>");
            std::process::exit(2);
        }
    }
}
