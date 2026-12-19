pub mod wasm_verifier;
pub mod wgsl_verifier;

#[cfg(test)]
mod tests {
    use super::wasm_verifier::*;
    use super::wgsl_verifier::*;
    use std::fs;
    use std::path::PathBuf;

    #[test]
    fn dogfood_real_vuro_v15_wasm_and_wgsl_outputs() {
        let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
        let wasm = fs::read(root.join("vuro/generated/verifier_kernels.wasm")).expect("read vuro wasm");
        let wrep = verify_wasm32_binary(&wasm, 0, 256).expect("real Vuro v1.5 wasm must verify clean");
        assert_eq!(wrep.import_count, 0);
        assert!(wrep.section_count >= 4);

        let wgsl = fs::read_to_string(root.join("vuro/generated/verifier_kernels.wgsl")).expect("read vuro wgsl");
        let grep = verify_wgsl_compute(&wgsl, 256).expect("real Vuro v1.5 wgsl must verify clean");
        assert_eq!(grep.compute_entries, 1);
        assert_eq!(grep.workgroup_dims, vec![(64, 1, 1)]);
        assert_eq!(grep.bindings, vec![(0, 0), (0, 1), (0, 2)]);
        assert_eq!(grep.barrier_count, 2);
    }

    #[test]
    fn adversarial_negative_wasm_and_wgsl_controls() {
        // Wasm negative controls
        assert_eq!(verify_wasm32_binary(b"not_wasm", 0, 256), Err("ERR_WASM_BAD_MAGIC"));
        assert_eq!(verify_wasm32_binary(b"\0asm\x02\0\0\0", 0, 256), Err("ERR_WASM_UNSUPPORTED_VERSION"));
        // Truncated section
        assert_eq!(verify_wasm32_binary(b"\0asm\x01\0\0\0\x01\x10\x00", 0, 256), Err("ERR_WASM_SECTION_TRUNCATED"));
        // Import section with 1 host import when 0 allowed
        let wasm_with_import = b"\0asm\x01\0\0\0\x02\x01\x01";
        assert_eq!(verify_wasm32_binary(wasm_with_import, 0, 256), Err("ERR_WASM_UNAUTHORIZED_HOST_IMPORTS"));
        // Memory section requesting 512 pages (> 256 cap)
        let wasm_big_mem = b"\0asm\x01\0\0\0\x05\x04\x01\x00\x80\x04";
        assert_eq!(verify_wasm32_binary(wasm_big_mem, 0, 256), Err("ERR_WASM_MEMORY_EXCEEDS_CAP"));

        // WGSL negative controls
        assert_eq!(verify_wgsl_compute("@compute @workgroup_size(64) fn f() { if (a) { }", 256), Err("ERR_WGSL_UNBALANCED_DELIMITERS"));
        assert_eq!(verify_wgsl_compute("@compute @workgroup_size(512, 1, 1) fn f() {}", 256), Err("ERR_WGSL_WORKGROUP_OVER_LIMIT"));
        assert_eq!(
            verify_wgsl_compute("@group(0) @binding(0) var<uniform> a: u32;\n@group(0) @binding(0) var<uniform> b: u32;\n@compute @workgroup_size(64) fn f() {}", 256),
            Err("ERR_WGSL_DUPLICATE_GROUP_BINDING")
        );
        let bad_barrier = "@compute @workgroup_size(64) fn f(@builtin(local_invocation_id) lid: vec3<u32>) {\n  if (lid.x < 32u) {\n    workgroupBarrier();\n  }\n}\n";
        assert_eq!(verify_wgsl_compute(bad_barrier, 256), Err("ERR_WGSL_NON_UNIFORM_BARRIER"));
    }
}
