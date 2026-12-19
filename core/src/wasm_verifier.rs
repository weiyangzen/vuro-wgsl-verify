//! Zero-dependency Wasm32 Binary Section, Import & Memory Determinism Verifier (Wasm Core 1.0/2.0).

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WasmAuditReport {
    pub bytes: usize,
    pub section_count: usize,
    pub import_count: usize,
    pub export_count: usize,
    pub initial_memory_pages: u32,
    pub max_memory_pages: Option<u32>,
    pub has_start_section: bool,
}

fn read_uleb128(data: &[u8], pos: &mut usize) -> Result<u32, &'static str> {
    let mut result: u32 = 0;
    let mut shift: u32 = 0;
    for _ in 0..5 {
        if *pos >= data.len() {
            return Err("ERR_WASM_TRUNCATED_LEB128");
        }
        let byte = data[*pos];
        *pos += 1;
        let low = (byte & 0x7F) as u32;
        if shift == 28 && (low > 0x0F) {
            return Err("ERR_WASM_LEB128_OVERFLOW");
        }
        result |= low << shift;
        if (byte & 0x80) == 0 {
            return Ok(result);
        }
        shift += 7;
    }
    Err("ERR_WASM_LEB128_TOO_LONG")
}

pub fn verify_wasm32_binary(
    bytes: &[u8],
    max_allowed_imports: usize,
    max_allowed_pages: u32,
) -> Result<WasmAuditReport, &'static str> {
    if bytes.len() < 8 {
        return Err("ERR_WASM_TOO_SHORT");
    }
    if &bytes[0..4] != b"\0asm" {
        return Err("ERR_WASM_BAD_MAGIC");
    }
    if &bytes[4..8] != &[1, 0, 0, 0] {
        return Err("ERR_WASM_UNSUPPORTED_VERSION");
    }

    let mut pos = 8usize;
    let mut last_sec_id: u8 = 0;
    let mut section_count = 0usize;
    let mut import_count = 0usize;
    let mut export_count = 0usize;
    let mut initial_memory_pages = 0u32;
    let mut max_memory_pages = None;
    let mut has_start_section = false;

    while pos < bytes.len() {
        let sec_id = bytes[pos];
        pos += 1;
        if sec_id > 12 {
            return Err("ERR_WASM_UNKNOWN_SECTION_ID");
        }
        // Standard sections 1..=12 must appear in strictly increasing order (note: DataCount=12 may precede Code=10 in bulk-memory)
        if sec_id != 0 && sec_id != 12 {
            if sec_id <= last_sec_id {
                return Err("ERR_WASM_SECTION_ORDER_VIOLATION");
            }
            last_sec_id = sec_id;
        }
        let sec_len = read_uleb128(bytes, &mut pos)? as usize;
        if pos.checked_add(sec_len).map_or(true, |end| end > bytes.len()) {
            return Err("ERR_WASM_SECTION_TRUNCATED");
        }
        let sec_body = &bytes[pos..pos + sec_len];
        pos += sec_len;
        section_count += 1;

        match sec_id {
            2 => {
                // Import section: count of imports
                let mut sp = 0usize;
                let cnt = read_uleb128(sec_body, &mut sp)? as usize;
                import_count = cnt;
            }
            5 => {
                // Memory section: vec(limits)
                let mut sp = 0usize;
                let cnt = read_uleb128(sec_body, &mut sp)? as usize;
                if cnt > 1 {
                    return Err("ERR_WASM_MULTI_MEMORY_FORBIDDEN");
                }
                if cnt == 1 {
                    if sp >= sec_body.len() { return Err("ERR_WASM_BAD_MEMORY_LIMITS"); }
                    let flags = sec_body[sp];
                    sp += 1;
                    let min_p = read_uleb128(sec_body, &mut sp)?;
                    initial_memory_pages = min_p;
                    if (flags & 1) != 0 {
                        let max_p = read_uleb128(sec_body, &mut sp)?;
                        if max_p < min_p {
                            return Err("ERR_WASM_MEMORY_MAX_LT_MIN");
                        }
                        max_memory_pages = Some(max_p);
                    }
                }
            }
            7 => {
                let mut sp = 0usize;
                export_count = read_uleb128(sec_body, &mut sp)? as usize;
            }
            8 => {
                has_start_section = true;
            }
            _ => {}
        }
    }

    if import_count > max_allowed_imports {
        return Err("ERR_WASM_UNAUTHORIZED_HOST_IMPORTS");
    }
    if initial_memory_pages > max_allowed_pages {
        return Err("ERR_WASM_MEMORY_EXCEEDS_CAP");
    }
    if let Some(mx) = max_memory_pages {
        if mx > max_allowed_pages {
            return Err("ERR_WASM_MAX_MEMORY_EXCEEDS_CAP");
        }
    }

    Ok(WasmAuditReport {
        bytes: bytes.len(),
        section_count,
        import_count,
        export_count,
        initial_memory_pages,
        max_memory_pages,
        has_start_section,
    })
}
