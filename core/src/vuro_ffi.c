#include "../../vuro/generated/verifier_kernels.c"

uint32_t vuro_ver_scan_hash(const uint8_t *ptr, uint32_t len, uint32_t seed) {
    VuroSlice_u8 s = { (uint8_t *)ptr, len };
    return vf_scan_wgsl_balance_hash(s, seed);
}

uint32_t vuro_ver_check_wg(uint32_t x, uint32_t y, uint32_t z, uint32_t max_inv) {
    return vf_check_workgroup_dims(x, y, z, max_inv);
}
