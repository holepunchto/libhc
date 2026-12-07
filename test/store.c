#include <assert.h>
#include <string.h>

#include <uv.h>

#include <hc/buffer.h>
#include <hc/core.h>
#include <hc/store.h>

#include "tmp.h"

static uint8_t block_data[64];

static const hc_buf_t block = {.len = sizeof(block_data), .buffer = block_data};

static void
fill(hc_hash_t hash, uint8_t value) {
  memset(hash, value, sizeof(hc_hash_t));
}

int
main() {
  char dir[2048];
  assert(hc_test_mkdtemp(dir, sizeof(dir), "libhc-store") == 0);

  memset(block_data, 0xcd, sizeof(block_data));

  hc_hash_t key_a, discovery_key_a, key_b, discovery_key_b, key_c, discovery_key_c, unknown;
  fill(key_a, 0xaa);
  fill(discovery_key_a, 0xab);
  fill(key_b, 0xba);
  fill(discovery_key_b, 0xbb);
  fill(key_c, 0xca);
  fill(discovery_key_c, 0xcb);
  fill(unknown, 0xff);

  hc_store_t *store;
  assert(hc_store_init(&store, dir, uv_default_loop()) == 0);

  hc_core_t *a;
  assert(hc_store_create(store, &a, key_a, discovery_key_a) == 0);
  assert(memcmp(hc_core_key(a), key_a, sizeof(hc_hash_t)) == 0);
  assert(memcmp(hc_core_discovery_key(a), discovery_key_a, sizeof(hc_hash_t)) == 0);
  assert(hc_core_length(a) == 0);
  assert(hc_core_append(a, &block, 1) == 0);

  hc_hash_t tree_hash_a;
  hc_core_tree_hash(a, tree_hash_a);
  hc_core_destroy(a);

  hc_core_t *b;
  assert(hc_store_create(store, &b, key_b, discovery_key_b) == 0);
  assert(hc_core_length(b) == 0);
  assert(hc_core_append(b, &block, 1) == 0);
  assert(hc_core_append(b, &block, 1) == 0);
  hc_core_destroy(b);

  // A core that was created can be got back with its state.
  assert(hc_store_get(store, &a, key_a, discovery_key_a) == 0);
  assert(memcmp(hc_core_key(a), key_a, sizeof(hc_hash_t)) == 0);
  assert(hc_core_length(a) == 1);
  assert(hc_core_byte_length(a) == sizeof(block_data));

  hc_hash_t tree_hash;
  hc_core_tree_hash(a, tree_hash);
  assert(memcmp(tree_hash, tree_hash_a, sizeof(tree_hash)) == 0);

  assert(hc_core_append(a, &block, 1) == 0);
  assert(hc_core_length(a) == 2);
  hc_core_destroy(a);

  hc_core_t *missing;
  assert(hc_store_get(store, &missing, key_a, unknown) < 0);

  hc_store_destroy(store);

  // Cores survive reopening the store, and a core created afterwards does not
  // overwrite them.
  assert(hc_store_init(&store, dir, uv_default_loop()) == 0);

  hc_core_t *c;
  assert(hc_store_create(store, &c, key_c, discovery_key_c) == 0);
  assert(hc_core_append(c, &block, 1) == 0);
  hc_core_destroy(c);

  assert(hc_store_get(store, &a, key_a, discovery_key_a) == 0);
  assert(hc_core_length(a) == 2);
  assert(hc_core_byte_length(a) == 2 * sizeof(block_data));
  hc_core_destroy(a);

  assert(hc_store_get(store, &b, key_b, discovery_key_b) == 0);
  assert(hc_core_length(b) == 2);
  hc_core_destroy(b);

  assert(hc_store_get(store, &c, key_c, discovery_key_c) == 0);
  assert(hc_core_length(c) == 1);
  hc_core_destroy(c);

  hc_store_destroy(store);
  hc_test_rmdir(dir);
  return 0;
}
