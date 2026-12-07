#include <assert.h>
#include <string.h>

#include <uv.h>

#include <hc/core.h>
#include <hc/store.h>

#include "tmp.h"

#define N          2000
#define BATCH_SIZE 7

static uint8_t data[N][8];
static hc_buf_t blocks[N];

int
main() {
  char dir[2048];
  assert(hc_test_mkdtemp(dir, sizeof(dir), "libhc-core") == 0);

  hc_store_t *store;
  assert(hc_store_init(&store, dir, uv_default_loop()) == 0);

  for (size_t i = 0; i < N; i++) {
    uint64_t value = i;
    memcpy(data[i], &value, sizeof(value));
    blocks[i].buffer = data[i];
    blocks[i].len = 1 + i % 8;
  }

  uint64_t byte_length = 0;
  for (size_t i = 0; i < N; i++) {
    byte_length += blocks[i].len;
  }

  // Appending the same blocks one at a time and in batches must produce the
  // same tree.
  hc_core_t *single;
  assert(hc_store_create(store, &single, (const uint8_t[32]){1}, (const uint8_t[32]){1}) == 0);

  for (size_t i = 0; i < N; i++) {
    assert(hc_core_append(single, &blocks[i], 1) == 0);
  }

  hc_core_t *batched;
  assert(hc_store_create(store, &batched, (const uint8_t[32]){2}, (const uint8_t[32]){2}) == 0);

  for (size_t i = 0; i < N; i += BATCH_SIZE) {
    size_t n = N - i < BATCH_SIZE ? N - i : BATCH_SIZE;
    assert(hc_core_append(batched, &blocks[i], n) == 0);
  }

  assert(hc_core_length(single) == N);
  assert(hc_core_length(batched) == N);
  assert(hc_core_byte_length(single) == byte_length);
  assert(hc_core_byte_length(batched) == byte_length);

  hc_hash_t a, b;
  hc_core_tree_hash(single, a);
  hc_core_tree_hash(batched, b);
  assert(memcmp(a, b, sizeof(a)) == 0);

  // Appending nothing leaves the core as it was.
  assert(hc_core_append(single, NULL, 0) == 0);
  assert(hc_core_length(single) == N);
  hc_core_tree_hash(single, b);
  assert(memcmp(a, b, sizeof(a)) == 0);

  hc_core_destroy(single);
  hc_core_destroy(batched);
  hc_store_destroy(store);
  hc_test_rmdir(dir);
  return 0;
}
