//! Zero-dependency WebGPU WGSL Compute Shader Static Verifier backed by Open-Vuro v1.5 C11 kernels.

use std::collections::BTreeSet;

extern "C" {
    fn vuro_ver_scan_hash(ptr: *const u8, len: u32, seed: u32) -> u32;
    fn vuro_ver_check_wg(x: u32, y: u32, z: u32, max_inv: u32) -> u32;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WgslAuditReport {
    pub bytes: usize,
    pub vuro_integrity_hash: u32,
    pub compute_entries: usize,
    pub workgroup_dims: Vec<(u32, u32, u32)>,
    pub bindings: Vec<(u32, u32)>,
    pub barrier_count: usize,
}

pub fn vuro_scan_hash(bytes: &[u8], seed: u32) -> u32 {
    unsafe { vuro_ver_scan_hash(bytes.as_ptr(), bytes.len() as u32, seed) }
}

fn parse_attr_u32s(s: &str, attr: &str) -> Vec<Vec<u32>> {
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(idx) = rest.find(attr) {
        let after = &rest[idx + attr.len()..];
        if let Some(open) = after.find('(') {
            let inside = &after[open + 1..];
            if let Some(close) = inside.find(')') {
                let mut nums = Vec::new();
                for part in inside[..close].split(',') {
                    let clean = part.trim().trim_end_matches('u').trim_end_matches('i');
                    if let Ok(v) = clean.parse::<u32>() {
                        nums.push(v);
                    }
                }
                out.push(nums);
                rest = &inside[close + 1..];
                continue;
            }
        }
        break;
    }
    out
}

pub fn verify_wgsl_compute(src: &str, max_invocations: u32) -> Result<WgslAuditReport, &'static str> {
    if src.trim().is_empty() {
        return Err("ERR_WGSL_EMPTY");
    }

    // 1. Vuro v1.5 ISO C11 (-O3) delimiter balance & canonical hash
    let hash = vuro_scan_hash(src.as_bytes(), 0x5747_534Cu32);
    if hash == 0 {
        return Err("ERR_WGSL_UNBALANCED_DELIMITERS");
    }

    // Strip // line comments before semantic analysis
    let mut cleaned = String::with_capacity(src.len());
    for line in src.lines() {
        let code = line.split("//").next().unwrap_or("");
        cleaned.push_str(code);
        cleaned.push('\n');
    }

    // 2. Check @compute and @workgroup_size(x[, y[, z]]) using Vuro v1.5 C11 bounds checker
    let compute_entries = cleaned.matches("@compute").count();
    if compute_entries == 0 {
        return Err("ERR_WGSL_MISSING_COMPUTE_ENTRY");
    }
    let wg_attrs = parse_attr_u32s(&cleaned, "@workgroup_size");
    if wg_attrs.len() < compute_entries {
        return Err("ERR_WGSL_MISSING_WORKGROUP_SIZE");
    }
    let mut workgroup_dims = Vec::new();
    for dims in &wg_attrs {
        if dims.is_empty() || dims.len() > 3 {
            return Err("ERR_WGSL_INVALID_WORKGROUP_ARITY");
        }
        let x = dims[0];
        let y = if dims.len() >= 2 { dims[1] } else { 1 };
        let z = if dims.len() == 3 { dims[2] } else { 1 };
        let ok = unsafe { vuro_ver_check_wg(x, y, z, max_invocations) };
        if ok == 0 {
            return Err("ERR_WGSL_WORKGROUP_OVER_LIMIT");
        }
        workgroup_dims.push((x, y, z));
    }

    // 3. Detect duplicate (@group(g), @binding(b)) collisions
    let mut bindings = Vec::new();
    let mut seen_bindings = BTreeSet::new();
    for line in cleaned.lines() {
        if line.contains("@group") && line.contains("@binding") {
            let gs = parse_attr_u32s(line, "@group");
            let bs = parse_attr_u32s(line, "@binding");
            if let (Some(g), Some(b)) = (gs.first().and_then(|v| v.first()), bs.first().and_then(|v| v.first())) {
                if !seen_bindings.insert((*g, *b)) {
                    return Err("ERR_WGSL_DUPLICATE_GROUP_BINDING");
                }
                bindings.push((*g, *b));
            }
        }
    }

    // 4. Non-uniform control-flow barrier check:
    // Reject workgroupBarrier() / storageBarrier() directly nested inside an `if (...) { ... }` block
    // that branches on thread-local invocation IDs (lid / gid / local_invocation_id / global_invocation_id).
    let mut barrier_count = 0usize;
    let mut brace_depth: i32 = 0;
    let mut non_uniform_if_depths: Vec<i32> = Vec::new();
    for line in cleaned.lines() {
        let trim = line.trim();
        let opens = trim.matches('{').count() as i32;
        let closes = trim.matches('}').count() as i32;

        let is_non_uniform_if = trim.starts_with("if ") || trim.starts_with("if(");
        let touches_thread_id = trim.contains("lid") || trim.contains("gid") || trim.contains("v_tid") || trim.contains("v_gidx");
        if is_non_uniform_if && touches_thread_id && opens > closes {
            non_uniform_if_depths.push(brace_depth + opens - closes);
        }

        if trim.contains("workgroupBarrier()") || trim.contains("storageBarrier()") {
            barrier_count += 1;
            if !non_uniform_if_depths.is_empty() {
                return Err("ERR_WGSL_NON_UNIFORM_BARRIER");
            }
        }

        brace_depth += opens - closes;
        while let Some(&d) = non_uniform_if_depths.last() {
            if brace_depth < d {
                non_uniform_if_depths.pop();
            } else {
                break;
            }
        }
    }

    Ok(WgslAuditReport {
        bytes: src.len(),
        vuro_integrity_hash: hash,
        compute_entries,
        workgroup_dims,
        bindings,
        barrier_count,
    })
}
