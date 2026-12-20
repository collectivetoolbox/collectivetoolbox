#ifndef DC_WASM_ASM_H
#define DC_WASM_ASM_H

/* Minimal Dc Wasm source -> WebAssembly binary assembler.
 * Intercepts __ctb_capability_yield() by replacing it with an import
 * env::__ctb_capability_yield () -> ().
 */

#include "dctf.h"

/* Assemble Dc Wasm source codepoints into Wasm binary bytes in `out`.
 * Sets *out_has_yield = 1 if __ctb_capability_yield was found and imported.
 * Sets *out_data_end to the end byte offset of packed active data segments.
 * Returns 0 on success, -1 on error.
 */
int dc_assemble_wasm(const cp_t *src, size_t src_len,
                     bytebuf_t *out,
                     int *out_has_yield,
                     unsigned long *out_data_end,
                     int verbose);

#endif
