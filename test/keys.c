#include <assert.h>
#include <stdbool.h>
#include <string.h>

#include <hc.h>
#include <hc/keys.h>

#define MAX UINT64_MAX

#define FF8 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff, 0xff

#define assert_key(key, ...) \
  do { \
    const uint8_t expected[] = {__VA_ARGS__}; \
    assert(equals(&(key), expected, sizeof(expected))); \
  } while (0)

static bool
equals(const hc_small_key_t *key, const uint8_t *expected, size_t len) {
  return key->buf.buffer == key->data && key->buf.len == len && memcmp(key->data, expected, len) == 0;
}

int
main() {
  hc_small_key_t key;

  hc_key_store_head(&key);
  assert_key(key, 0x00);

  hc_hash_t discovery_key;
  for (size_t i = 0; i < sizeof(discovery_key); i++)
    discovery_key[i] = (uint8_t) i;

  hc_key_store_core(&key, discovery_key);
  assert_key(key, 0x01, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31);

  hc_key_core_core(&key, 0xfb);
  assert_key(key, 0x03, 0xfb);

  hc_key_core_data(&key, 0xfc);
  assert_key(key, 0x04, 0xfc, 0x00, 0xfc);

  hc_key_core_auth(&key, 0xffff);
  assert_key(key, 0x03, 0xfc, 0xff, 0xff, 0x00);

  hc_key_core_sessions(&key, 0x10000);
  assert_key(key, 0x03, 0xfd, 0x00, 0x01, 0x00, 0x00, 0x01);

  hc_key_core_head(&key, 0xffffffff);
  assert_key(key, 0x04, 0xfd, 0xff, 0xff, 0xff, 0xff, 0x00);

  hc_key_core_dependency(&key, 0x100000000);
  assert_key(key, 0x04, 0xfe, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x00, 0x01);

  hc_key_core_hints(&key, MAX);
  assert_key(key, 0x04, 0xfe, FF8, 0x02);

  hc_key_core_block(&key, 1, 2);
  assert_key(key, 0x04, 0x01, 0x03, 0x02);

  hc_key_core_tree(&key, 1, 0x1234);
  assert_key(key, 0x04, 0x01, 0x04, 0xfc, 0x12, 0x34);

  hc_key_core_mark(&key, MAX, MAX);
  assert_key(key, 0x04, 0xfe, FF8, 0x08, 0xfe, FF8);

  return 0;
}
