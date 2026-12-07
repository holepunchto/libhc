#include <assert.h>
#include <string.h>

#include <uv.h>

#include <hc/core.h>
#include <hc/store.h>

#include "hex.h"
#include "tmp.h"

// The expected value was computed with hypercore-crypto, which libhc must stay
// compatible with.
int
main() {
  char dir[2048];
  assert(hc_test_mkdtemp(dir, sizeof(dir), "libhc-merkle-tree") == 0);

  hc_store_t *store;
  assert(hc_store_init(&store, dir, uv_default_loop()) == 0);

  hc_core_t *core;
  assert(hc_store_create(store, &core, (const uint8_t[32]){0}, (const uint8_t[32]){0}) == 0);

  hc_buf_t blocks[5];
  for (size_t i = 0; i < 5; i++) {
    blocks[i].buffer = (uint8_t *) &"abcde"[i];
    blocks[i].len = 1;
  }

  assert(hc_core_append(core, blocks, 3) == 0);
  assert(hc_core_append(core, &blocks[3], 2) == 0);

  assert(hc_core_length(core) == 5);
  assert(hc_core_byte_length(core) == 5);

  hc_hash_t tree_hash;
  hc_core_tree_hash(core, tree_hash);
  assert(hc_test_equals_hex(tree_hash, HC_CRYPTO_HASH_SIZE, "93745e7d61224e1cfdb6004d598bb7a58535e9485fb74182c55beb1eac67a641"));

  hc_core_destroy(core);
  hc_store_destroy(store);
  hc_test_rmdir(dir);
  return 0;
}
