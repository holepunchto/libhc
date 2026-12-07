#ifndef HC_CORE_H
#define HC_CORE_H

#include <stddef.h>
#include <stdint.h>

#include "buffer.h"
#include "crypto.h"
#include "export.h"

#ifdef __cplusplus
extern "C" {
#endif

typedef struct hc_core_s hc_core_t;

HC_EXPORT void
hc_core_destroy(hc_core_t *core);

HC_EXPORT int
hc_core_append(hc_core_t *core, const hc_buf_t *buffers, size_t count);

// Roll the in-memory state to the given length. Loads the root nodes from
// storage and recomputes byte_length. Stubbed for now.
HC_EXPORT int
hc_core_checkout(hc_core_t *core, uint64_t length);

HC_EXPORT const uint8_t *
hc_core_key(const hc_core_t *core);

HC_EXPORT const uint8_t *
hc_core_discovery_key(const hc_core_t *core);

HC_EXPORT uint64_t
hc_core_length(const hc_core_t *core);

HC_EXPORT uint64_t
hc_core_byte_length(const hc_core_t *core);

HC_EXPORT void
hc_core_tree_hash(const hc_core_t *core, hc_hash_t result);

#ifdef __cplusplus
}
#endif

#endif // HC_CORE_H
