#include <assert.h>
#include <stdio.h>
#include <string.h>

#include <uv.h>

#include <hc/core.h>
#include <hc/store.h>

#include "../tmp.h"

#define N          100000
#define BATCH_SIZE 32

static uint64_t
now_ns() {
  uv_timespec64_t ts;
  uv_clock_gettime(UV_CLOCK_MONOTONIC, &ts);
  return (uint64_t) ts.tv_sec * 1000000000ULL + (uint64_t) ts.tv_nsec;
}

int
main() {
  char dir[2048];
  assert(hc_test_mkdtemp(dir, sizeof(dir), "libhc-bench-append-batched") == 0);

  hc_store_t *store;
  assert(hc_store_init(&store, dir, uv_default_loop()) == 0);

  hc_core_t *core;
  assert(hc_store_create(store, &core, (const uint8_t[32]){0}, (const uint8_t[32]){0}) == 0);

  uint8_t block_data[1024];
  memset(block_data, 0xcd, sizeof(block_data));

  hc_buf_t batch[BATCH_SIZE];
  for (size_t i = 0; i < BATCH_SIZE; i++) {
    batch[i].len = sizeof(block_data);
    batch[i].buffer = block_data;
  }

  uint64_t t0 = now_ns();

  for (size_t i = 0; i < N; i += BATCH_SIZE) {
    size_t n = (N - i) < BATCH_SIZE ? (N - i) : BATCH_SIZE;
    assert(hc_core_append(core, batch, n) == 0);
  }

  uint64_t elapsed_ns = now_ns() - t0;
  double elapsed_ms = elapsed_ns / 1e6;
  double per_block_us = elapsed_ns / 1e3 / N;

  printf("appended %d blocks in batches of %d in %.2f ms (%.2f us/block)\n", N, BATCH_SIZE, elapsed_ms, per_block_us);

  hc_core_destroy(core);
  hc_store_destroy(store);
  hc_test_rmdir(dir);
  return 0;
}
